# Записи 887001–888000

[По модулям](README.md) · [Предыдущий том](symbols-0887.md) · [Следующий том](symbols-0889.md)

<a id="sym-887001"></a>

## vrpn_BaseClassUnique::SendTextMessageBoundCall::SendTextMessageBoundCall

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_BaseClass.h, строка 212 · function

```
vrpn_BaseClassUnique::SendTextMessageBoundCall::SendTextMessageBoundCall(SendTextMessageBoundCall const & other)
```

AST · строки 212–216

```
213 Инициализирует — : _p(other._p) , _severity(other._severity)
215 Пустое тело функции.
```

<a id="sym-887002"></a>

## vrpn_BaseClassUnique::SendTextMessageBoundCall::operator ()

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_BaseClass.h, строка 218 · function

```
int vrpn_BaseClassUnique::SendTextMessageBoundCall::operator ()(const char * msg) const
```

AST · строки 218–223

```
220 Объявляет — struct timeval timestamp;
221 Вызывает vrpn_gettimeofday(&timestamp, NULL)
222 Возвращает _p->send_text_message(msg, timestamp, _severity)
```

<a id="sym-887003"></a>

## vrpn_BaseClassUnique::register_autodeleted_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_BaseClass.h, строка 242 · prototype

```
int vrpn_BaseClassUnique::register_autodeleted_handler(vrpn_int32 type,vrpn_MESSAGEHANDLER handler,void * userdata,vrpn_int32 sender=vrpn_ANY_SENDER)
```

Комментарий исходника

```
Registers a handler with the connection, and remembers to delete at
destruction.
This is a wrapper for the vrpn_Connection call that registers
message handlers.  It should be used rather than the connection's
function because this one will remember to unregister all of its handlers
at object deletion time.
```

<a id="sym-887004"></a>

## vrpn_BaseClassUnique::encode_text_message_to_buffer

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_BaseClass.h, строка 249 · prototype

```
int vrpn_BaseClassUnique::encode_text_message_to_buffer(char * buf,vrpn_TEXT_SEVERITY severity,vrpn_uint32 level,const char * msg)
```

Комментарий исходника

```
Encodes the body of the text message into a buffer, preparing for
sending
```

<a id="sym-887005"></a>

## vrpn_BaseClassUnique::decode_text_message_from_buffer

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_BaseClass.h, строка 255 · prototype

```
int vrpn_BaseClassUnique::decode_text_message_from_buffer(char * msg,vrpn_TEXT_SEVERITY * severity,vrpn_uint32 * level,const char * buf)
```

Комментарий исходника

```
Decodes the body of the text message from a buffer from the connection
```

<a id="sym-887006"></a>

## vrpn_BaseClassUnique::send_text_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_BaseClass.h, строка 261 · prototype

```
int vrpn_BaseClassUnique::send_text_message(const char * msg,struct timeval timestamp,vrpn_TEXT_SEVERITY type=vrpn_TEXT_NORMAL,vrpn_uint32 level=0)
```

Комментарий исходника

```
Sends a NULL-terminated text message from the device d_sender_id
```

<a id="sym-887007"></a>

## vrpn_BaseClassUnique::send_text_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_BaseClass.h, строка 270 · function

```
SendTextMessageBoundCall vrpn_BaseClassUnique::send_text_message(vrpn_TEXT_SEVERITY type=vrpn_TEXT_NORMAL)
```

Возвращает результат SendTextMessageBoundCall с аргументами this, type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–273

```
272 Возвращает SendTextMessageBoundCall(this, type)
```

<a id="sym-887008"></a>

## vrpn_BaseClassUnique::server_mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_BaseClass.h, строка 278 · prototype

```
void vrpn_BaseClassUnique::server_mainloop(void)
```

Комментарий исходника

```
Handles functions that all servers should provide in their mainloop()
(ping/pong, for example)
Should be called by all servers in their mainloop()
```

<a id="sym-887009"></a>

## vrpn_BaseClassUnique::client_mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_BaseClass.h, строка 283 · prototype

```
void vrpn_BaseClassUnique::client_mainloop(void)
```

Комментарий исходника

```
Handles functions that all clients should provide in their mainloop()
(warning of no server, for example)
Should be called by all clients in their mainloop()
```

<a id="sym-887010"></a>

## vrpn_BaseClassUnique::handle_ping

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_BaseClass.h, строка 305 · prototype

```
int VRPN_CALLBACK vrpn_BaseClassUnique::handle_ping(void * userdata,vrpn_HANDLERPARAM p)
```

Комментарий исходника

```
Used by client/server code to request/send "server is alive" (pong)
message
```

<a id="sym-887011"></a>

## vrpn_BaseClassUnique::handle_pong

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_BaseClass.h, строка 306 · prototype

```
int VRPN_CALLBACK vrpn_BaseClassUnique::handle_pong(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887012"></a>

## vrpn_BaseClassUnique::handle_connection_dropped

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_BaseClass.h, строка 308 · prototype

```
int VRPN_CALLBACK vrpn_BaseClassUnique::handle_connection_dropped(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887013"></a>

## vrpn_BaseClassUnique::initiate_ping_cycle

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_BaseClass.h, строка 309 · prototype

```
void vrpn_BaseClassUnique::initiate_ping_cycle(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887014"></a>

## vrpn_BaseClass::vrpn_BaseClass

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_BaseClass.h, строка 321 · prototype

```
vrpn_BaseClass::vrpn_BaseClass(const char * name,vrpn_Connection * c=NULL)
```

Комментарий исходника

```
Names the device and assigns or opens connection,
calls registration methods
```

<a id="sym-887015"></a>

## vrpn_BaseClass::~vrpn_BaseClass

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_BaseClass.h, строка 323 · prototype

```
vrpn_BaseClass::~vrpn_BaseClass()
```

Реализация для этой записи пока не установлена.

<a id="sym-887016"></a>

## vrpn_BaseClass::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_BaseClass.h, строка 331 · prototype

```
void vrpn_BaseClass::mainloop()
```

Явное объявление · строки 331–331

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-887017"></a>

## vrpn_BaseClass::init

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_BaseClass.h, строка 336 · prototype

```
int vrpn_BaseClass::init(void)
```

Комментарий исходника

```
Initialize things that the constructor can't. Returns 0 on
success, -1 on failure.
```

<a id="sym-887018"></a>

## vrpn_BaseClass::register_senders

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_BaseClass.h, строка 340 · prototype

```
int vrpn_BaseClass::register_senders(void)
```

Комментарий исходника

```
Register the sender for this device (by default, the name of the
device). Return 0 on success, -1 on fail.
```

<a id="sym-887019"></a>

## vrpn_BaseClass::register_types

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_BaseClass.h, строка 344 · prototype

```
int vrpn_BaseClass::register_types(void)
```

Явное объявление · строки 344–344

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-887020"></a>

## vrpn_Callback_List::operator =

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_BaseClass.h, строка 373 · function

```
void vrpn_Callback_List::operator =(const vrpn_Callback_List & from)
```

AST · строки 373–391

```
376 Объявляет — CHANGELIST_ENTRY *current, *next;
377 Записывает в current значение d_change_list
378 Цикл с условием — while (current != NULL)
379   Записывает в next значение current->next
380   Операция — delete current
381   Записывает в current значение next
386 Записывает в current значение from.d_change_list
387 Цикл с условием — while (current != NULL)
388   Вызывает register_handler(current->userdata, current->handler)
389   Записывает в current значение current->next
```

<a id="sym-887021"></a>

## vrpn_Callback_List::register_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_BaseClass.h, строка 394 · function

```
int vrpn_Callback_List::register_handler(void * userdata,HANDLER_TYPE handler)
```

AST · строки 394–420

```
396 Объявляет — CHANGELIST_ENTRY *new_entry;
399 Если (handler == NULL)
400   Вызывает fprintf(stderr, "vrpn_Callback_List::register_handler(): NULL handler\n")
402   Возвращает -1
406 Если ((new_entry = new CHANGELIST_ENTRY) == NULL)
407   Вызывает fprintf(stderr, "vrpn_Callback_List::register_handler(): Out of memory\n")
409   Возвращает -1
411 Записывает в new_entry->handler значение handler
412 Записывает в new_entry->userdata значение userdata
416 Записывает в new_entry->next значение d_change_list
417 Записывает в d_change_list значение new_entry
419 Возвращает 0
```

<a id="sym-887022"></a>

## vrpn_Callback_List::unregister_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_BaseClass.h, строка 423 · function

```
int vrpn_Callback_List::unregister_handler(void * userdata,HANDLER_TYPE handler)
```

AST · строки 423–451

```
426 Объявляет — CHANGELIST_ENTRY *victim, **snitch;
430 Записывает в snitch значение &d_change_list
431 Записывает в victim значение *snitch
432 Цикл с условием — while ((victim != NULL) && ((victim->handler != handler) || (victim->userdata != userdata)))
434   Записывает в snitch значение &((*snitch)->next)
435   Записывает в victim значение victim->next
439 Если (victim == NULL)
440   Вызывает fprintf( stderr, "vrpn_Callback_List::unregister_handler: No such handler\n")
443   Возвращает -1
447 Записывает в *snitch значение victim->next
448 Операция — delete victim
450 Возвращает 0
```

<a id="sym-887023"></a>

## vrpn_Callback_List::call_handlers

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_BaseClass.h, строка 454 · function

```
void vrpn_Callback_List::call_handlers(const CALLBACK_STRUCT & info)
```

AST · строки 454–461

```
456 Объявляет — CHANGELIST_ENTRY *handler = d_change_list;
457 Цикл с условием — while (handler != NULL)
458   Вызывает handler->handler(handler->userdata, info)
459   Записывает в handler значение handler->next
```

<a id="sym-887024"></a>

## vrpn_Callback_List::vrpn_Callback_List

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_BaseClass.h, строка 464 · function

```
vrpn_Callback_List::vrpn_Callback_List()
```

AST · строки 464–465

```
465 Инициализирует — : d_change_list(NULL)
465 Пустое тело функции.
```

<a id="sym-887025"></a>

## vrpn_Callback_List::~vrpn_Callback_List

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_BaseClass.h, строка 468 · function

```
vrpn_Callback_List::~vrpn_Callback_List()
```

AST · строки 468–475

```
470 Цикл с условием — while (d_change_list != NULL)
471   Объявляет — CHANGELIST_ENTRY *next = d_change_list->next;
472   Операция — delete d_change_list
473   Записывает в d_change_list значение next
```

<a id="sym-887026"></a>

## vrpn_Button::vrpn_Button

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 32 · prototype

```
vrpn_Button::vrpn_Button(const char * name,vrpn_Connection * c=NULL)
```

Вхождение вызова · строки 32–32

```
32 В теле другой функции вызывается vrpn_Button(const char *name, vrpn_Connection *c = NULL). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887027"></a>

## vrpn_Button::~vrpn_Button

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 33 · prototype

```
vrpn_Button::~vrpn_Button(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887028"></a>

## vrpn_Button::print

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 36 · prototype

```
void vrpn_Button::print(void)
```

Комментарий исходника

```
Print the status of the button
```

<a id="sym-887029"></a>

## vrpn_Button::set_momentary

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 38 · prototype

```
void vrpn_Button::set_momentary(vrpn_int32 which_button)
```

Реализация для этой записи пока не установлена.

<a id="sym-887030"></a>

## vrpn_Button::set_toggle

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 39 · prototype

```
void vrpn_Button::set_toggle(vrpn_int32 which_button,vrpn_int32 current_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-887031"></a>

## vrpn_Button::set_all_momentary

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 40 · prototype

```
void vrpn_Button::set_all_momentary(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887032"></a>

## vrpn_Button::set_all_toggle

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 41 · prototype

```
void vrpn_Button::set_all_toggle(vrpn_int32 default_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-887033"></a>

## vrpn_Button::register_types

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 53 · prototype

```
int vrpn_Button::register_types(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887034"></a>

## vrpn_Button::report_changes

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 54 · prototype

```
void vrpn_Button::report_changes(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887035"></a>

## vrpn_Button::report_states

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 55 · prototype

```
void vrpn_Button::report_states(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887036"></a>

## vrpn_Button::encode_to

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 56 · prototype

```
vrpn_int32 vrpn_Button::encode_to(char * buf,vrpn_int32 button,vrpn_int32 state)
```

Реализация для этой записи пока не установлена.

<a id="sym-887037"></a>

## vrpn_Button::encode_states_to

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 58 · prototype

```
vrpn_int32 vrpn_Button::encode_states_to(char * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-887038"></a>

## vrpn_Button_Filter::set_momentary

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 68 · prototype

```
void vrpn_Button_Filter::set_momentary(vrpn_int32 which_button)
```

Реализация для этой записи пока не установлена.

<a id="sym-887039"></a>

## vrpn_Button_Filter::set_toggle

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 69 · prototype

```
void vrpn_Button_Filter::set_toggle(vrpn_int32 which_button,vrpn_int32 current_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-887040"></a>

## vrpn_Button_Filter::set_all_momentary

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 70 · prototype

```
void vrpn_Button_Filter::set_all_momentary(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887041"></a>

## vrpn_Button_Filter::set_all_toggle

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 71 · prototype

```
void vrpn_Button_Filter::set_all_toggle(vrpn_int32 default_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-887042"></a>

## vrpn_Button_Filter::set_alerts

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 72 · prototype

```
void vrpn_Button_Filter::set_alerts(vrpn_int32)
```

Реализация для этой записи пока не установлена.

<a id="sym-887043"></a>

## vrpn_Button_Filter::vrpn_Button_Filter

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 76 · prototype

```
vrpn_Button_Filter::vrpn_Button_Filter(const char *,vrpn_Connection * c=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-887044"></a>

## vrpn_Button_Filter::encode_states_to

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 79 · prototype

```
vrpn_int32 vrpn_Button_Filter::encode_states_to(char * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-887045"></a>

## vrpn_Button_Filter::report_changes

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 80 · prototype

```
void vrpn_Button_Filter::report_changes(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887046"></a>

## vrpn_Button_Filter::handle_ping_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 86 · prototype

```
int VRPN_CALLBACK vrpn_Button_Filter::handle_ping_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887047"></a>

## vrpn_Button_Server::vrpn_Button_Server

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 100 · prototype

```
vrpn_Button_Server::vrpn_Button_Server(const char * name,vrpn_Connection * c,int numbuttons=1)
```

Вхождение вызова · строки 100–101

```
100 В теле другой функции вызывается vrpn_Button_Server(const char *name, vrpn_Connection *c, int numbuttons = 1). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887048"></a>

## vrpn_Button_Server::number_of_buttons

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 104 · prototype

```
int vrpn_Button_Server::number_of_buttons(void)
```

Комментарий исходника

```
Tells how many buttons there are (may be clipped to MAX_BUTTONS)
```

<a id="sym-887049"></a>

## vrpn_Button_Server::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 108 · prototype

```
void vrpn_Button_Server::mainloop()
```

Комментарий исходника

```
Called once each time through the server program's mainloop to handle
various functions (like setting toggles, reporting changes, etc).
```

<a id="sym-887050"></a>

## vrpn_Button_Server::set_button

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 111 · prototype

```
int vrpn_Button_Server::set_button(int button,int new_value)
```

Комментарий исходника

```
Allows the server program to set current button states (to 0 or 1)
```

<a id="sym-887051"></a>

## vrpn_Button_Example_Server::vrpn_Button_Example_Server

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 122 · prototype

```
vrpn_Button_Example_Server::vrpn_Button_Example_Server(const char * name,vrpn_Connection * c,int numbuttons=1,vrpn_float64 rate=1.0)
```

Вхождение вызова · строки 122–123

```
122 В теле другой функции вызывается vrpn_Button_Example_Server(const char *name, vrpn_Connection *c, int numbuttons = 1, vrpn_float64 rate = 1.0). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887052"></a>

## vrpn_Button_Example_Server::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 125 · prototype

```
void vrpn_Button_Example_Server::mainloop()
```

Реализация для этой записи пока не установлена.

<a id="sym-887053"></a>

## vrpn_Button_Parallel::vrpn_Button_Parallel

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 138 · prototype

```
vrpn_Button_Parallel::vrpn_Button_Parallel(const char * name,vrpn_Connection * connection,int portno,unsigned porthex=0)
```

Комментарий исходника

```
Open a button connected to the local machine, talk to the
outside world through the connection.
```

<a id="sym-887054"></a>

## vrpn_Button_Parallel::~vrpn_Button_Parallel

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 140 · prototype

```
vrpn_Button_Parallel::~vrpn_Button_Parallel()
```

Реализация для этой записи пока не установлена.

<a id="sym-887055"></a>

## vrpn_Button_Parallel::read

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 146 · prototype

```
void vrpn_Button_Parallel::read(void)
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-887056"></a>

## vrpn_Button_Parallel::openGiveIO

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 148 · prototype

```
int vrpn_Button_Parallel::openGiveIO(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887057"></a>

## vrpn_Button_Python::vrpn_Button_Python

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 161 · prototype

```
vrpn_Button_Python::vrpn_Button_Python(const char * name,vrpn_Connection * c,int p)
```

Вхождение вызова · строки 161–161

```
161 В теле другой функции вызывается vrpn_Button_Python(const char *name, vrpn_Connection *c, int p). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887058"></a>

## vrpn_Button_Python::vrpn_Button_Python

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 162 · prototype

```
vrpn_Button_Python::vrpn_Button_Python(const char * name,vrpn_Connection * c,int p,unsigned ph)
```

Реализация для этой записи пока не установлена.

<a id="sym-887059"></a>

## vrpn_Button_Python::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 165 · prototype

```
void vrpn_Button_Python::mainloop()
```

Реализация для этой записи пока не установлена.

<a id="sym-887060"></a>

## vrpn_Button_Python::read

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 168 · prototype

```
void vrpn_Button_Python::read(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887061"></a>

## vrpn_Button_Serial::vrpn_Button_Serial

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 175 · prototype

```
vrpn_Button_Serial::vrpn_Button_Serial(const char * name,vrpn_Connection * c,const char * port="/dev/ttyS1/",long baud=38400)
```

Вхождение вызова · строки 175–176

```
175 В теле другой функции вызывается vrpn_Button_Serial(const char *name, vrpn_Connection *c, const char *port = "/dev/ttyS1/", long baud = 38400). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887062"></a>

## vrpn_Button_Serial::~vrpn_Button_Serial

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 177 · prototype

```
vrpn_Button_Serial::~vrpn_Button_Serial()
```

Реализация для этой записи пока не установлена.

<a id="sym-887063"></a>

## vrpn_Button_Serial::read

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 189 · prototype

```
void vrpn_Button_Serial::read()
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-887064"></a>

## vrpn_Button_PinchGlove::vrpn_Button_PinchGlove

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 199 · prototype

```
vrpn_Button_PinchGlove::vrpn_Button_PinchGlove(const char * name,vrpn_Connection * c,const char * port="/dev/ttyS1/",long baud=38400)
```

Вхождение вызова · строки 199–200

```
199 В теле другой функции вызывается vrpn_Button_PinchGlove(const char *name, vrpn_Connection *c, const char *port = "/dev/ttyS1/", long baud = 38400). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887065"></a>

## vrpn_Button_PinchGlove::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 202 · prototype

```
void vrpn_Button_PinchGlove::mainloop()
```

Реализация для этой записи пока не установлена.

<a id="sym-887066"></a>

## vrpn_Button_PinchGlove::read

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 206 · prototype

```
void vrpn_Button_PinchGlove::read()
```

Реализация для этой записи пока не установлена.

<a id="sym-887067"></a>

## vrpn_Button_PinchGlove::report_no_timestamp

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 208 · prototype

```
void vrpn_Button_PinchGlove::report_no_timestamp()
```

Реализация для этой записи пока не установлена.

<a id="sym-887068"></a>

## vrpn_Button_Remote::vrpn_Button_Remote

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 255 · prototype

```
vrpn_Button_Remote::vrpn_Button_Remote(const char * name,vrpn_Connection * cn=NULL)
```

Комментарий исходника

```
The name of the button device to connect to. Optional second
argument is used when you already have an open connection you
want it to listen on.
```

<a id="sym-887069"></a>

## vrpn_Button_Remote::~vrpn_Button_Remote

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 256 · prototype

```
vrpn_Button_Remote::~vrpn_Button_Remote(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887070"></a>

## vrpn_Button_Remote::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 259 · prototype

```
void vrpn_Button_Remote::mainloop()
```

Комментарий исходника

```
This routine calls the mainloop of the connection it's on
```

<a id="sym-887071"></a>

## vrpn_Button_Remote::register_change_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 262 · function

```
int vrpn_Button_Remote::register_change_handler(void * userdata,vrpn_BUTTONCHANGEHANDLER handler)
```

Возвращает результат d_callback_list.register_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–266

```
265 Возвращает d_callback_list.register_handler(userdata, handler)
```

<a id="sym-887072"></a>

## vrpn_Button_Remote::unregister_change_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 267 · function

```
int vrpn_Button_Remote::unregister_change_handler(void * userdata,vrpn_BUTTONCHANGEHANDLER handler)
```

Возвращает результат d_callback_list.unregister_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–271

```
270 Возвращает d_callback_list.unregister_handler(userdata, handler)
```

<a id="sym-887073"></a>

## vrpn_Button_Remote::register_states_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 274 · function

```
int vrpn_Button_Remote::register_states_handler(void * userdata,vrpn_BUTTONSTATESHANDLER handler)
```

Возвращает результат d_states_callback_list.register_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–278

```
277 Возвращает d_states_callback_list.register_handler(userdata, handler)
```

<a id="sym-887074"></a>

## vrpn_Button_Remote::unregister_states_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 279 · function

```
int vrpn_Button_Remote::unregister_states_handler(void * userdata,vrpn_BUTTONSTATESHANDLER handler)
```

Возвращает результат d_states_callback_list.unregister_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–283

```
282 Возвращает d_states_callback_list.unregister_handler(userdata, handler)
```

<a id="sym-887075"></a>

## vrpn_Button_Remote::handle_change_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 288 · prototype

```
int VRPN_CALLBACK vrpn_Button_Remote::handle_change_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887076"></a>

## vrpn_Button_Remote::handle_states_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Button.h, строка 292 · prototype

```
int VRPN_CALLBACK vrpn_Button_Remote::handle_states_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887077"></a>

## vrpn::BoundEndpointAllocator::BoundEndpointAllocator

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 178 · function

```
vrpn::BoundEndpointAllocator::BoundEndpointAllocator()
```

AST · строки 178–183

```
179 Инициализирует — : epa_(NULL) , conn_(NULL) , numActiveEndpoints_(NULL)
182 Пустое тело функции.
```

<a id="sym-887078"></a>

## vrpn::BoundEndpointAllocator::BoundEndpointAllocator

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 184 · function

```
vrpn::BoundEndpointAllocator::BoundEndpointAllocator(vrpn_EndpointAllocator epa,vrpn_Connection * conn,vrpn_int32 * numActiveEndpoints=NULL)
```

AST · строки 184–191

```
187 Инициализирует — : epa_(epa) , conn_(conn) , numActiveEndpoints_(numActiveEndpoints)
190 Пустое тело функции.
```

<a id="sym-887079"></a>

## vrpn::BoundEndpointAllocator::operator ()

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 196 · function

```
return_type vrpn::BoundEndpointAllocator::operator ()() const
```

AST · строки 196–202

```
198 Если (!epa_)
199   Возвращает NULL
201 Возвращает (*epa_)(conn_, numActiveEndpoints_)
```

<a id="sym-887080"></a>

## vrpn::BoundEndpointAllocator::operator ()

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 205 · function

```
return_type vrpn::BoundEndpointAllocator::operator ()(vrpn_int32 * alternateNumActiveEndpoints) const
```

AST · строки 205–211

```
207 Если (!epa_)
208   Возвращает NULL
210 Возвращает (*epa_)(conn_, alternateNumActiveEndpoints)
```

<a id="sym-887081"></a>

## vrpn_Endpoint::vrpn_Endpoint

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 255 · prototype

```
vrpn_Endpoint::vrpn_Endpoint(vrpn_TypeDispatcher * dispatcher,vrpn_int32 * connectedEndpointCounter)
```

Вхождение вызова · строки 255–256

```
255 В теле другой функции вызывается vrpn_Endpoint(vrpn_TypeDispatcher *dispatcher, vrpn_int32 *connectedEndpointCounter). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887082"></a>

## vrpn_Endpoint::~vrpn_Endpoint

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 257 · prototype

```
vrpn_Endpoint::~vrpn_Endpoint(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887083"></a>

## vrpn_Endpoint::local_type_id

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 263 · prototype

```
int vrpn_Endpoint::local_type_id(vrpn_int32 remote_type) const
```

Комментарий исходника

```
Returns the local mapping for the remote type (-1 if none).
```

<a id="sym-887084"></a>

## vrpn_Endpoint::local_sender_id

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 266 · prototype

```
int vrpn_Endpoint::local_sender_id(vrpn_int32 remote_sender) const
```

Комментарий исходника

```
Returns the local mapping for the remote sender (-1 if none).
```

<a id="sym-887085"></a>

## vrpn_Endpoint::doing_okay

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 268 · prototype

```
vrpn_bool vrpn_Endpoint::doing_okay(void) const
```

Явное объявление · строки 268–268

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-887086"></a>

## vrpn_Endpoint::init

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 274 · prototype

```
void vrpn_Endpoint::init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887087"></a>

## vrpn_Endpoint::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 276 · prototype

```
int vrpn_Endpoint::mainloop(timeval * timeout)
```

Явное объявление · строки 276–276

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-887088"></a>

## vrpn_Endpoint::clear_other_senders_and_types

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 281 · prototype

```
void vrpn_Endpoint::clear_other_senders_and_types(void)
```

Комментарий исходника

```
Clear out the remote mapping list. This is done when a
connection is dropped and we want to try and re-establish
it.
```

<a id="sym-887089"></a>

## vrpn_Endpoint::newLocalSender

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 286 · prototype

```
int vrpn_Endpoint::newLocalSender(const char * name,vrpn_int32 which)
```

Комментарий исходника

```
A new local sender or type has been established; set
the local type for it if the other side has declared it.
Return 1 if the other side has one, 0 if not.
```

<a id="sym-887090"></a>

## vrpn_Endpoint::newLocalType

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 287 · prototype

```
int vrpn_Endpoint::newLocalType(const char * name,vrpn_int32 which)
```

Реализация для этой записи пока не установлена.

<a id="sym-887091"></a>

## vrpn_Endpoint::newRemoteType

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 292 · prototype

```
int vrpn_Endpoint::newRemoteType(cName type_name,vrpn_int32 remote_id,vrpn_int32 local_id)
```

Комментарий исходника

```
Adds a new remote type/sender and returns its index.
Returns -1 on error.
@{
```

<a id="sym-887092"></a>

## vrpn_Endpoint::newRemoteSender

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 294 · prototype

```
int vrpn_Endpoint::newRemoteSender(cName sender_name,vrpn_int32 remote_id,vrpn_int32 local_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-887093"></a>

## vrpn_Endpoint::pack_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 300 · prototype

```
int vrpn_Endpoint::pack_message(vrpn_uint32 len,struct timeval time,vrpn_int32 type,vrpn_int32 sender,const char * buffer,vrpn_uint32 class_of_service)
```

Явное объявление · строки 300–300

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-887094"></a>

## vrpn_Endpoint::send_pending_reports

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 308 · prototype

```
int vrpn_Endpoint::send_pending_reports(void)
```

Явное объявление · строки 308–308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-887095"></a>

## vrpn_Endpoint::pack_log_description

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 310 · prototype

```
int vrpn_Endpoint::pack_log_description(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887096"></a>

## vrpn_Endpoint::setup_new_connection

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 313 · prototype

```
int vrpn_Endpoint::setup_new_connection(void)
```

Явное объявление · строки 313–313

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-887097"></a>

## vrpn_Endpoint::poll_for_cookie

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 317 · prototype

```
void vrpn_Endpoint::poll_for_cookie(const timeval * timeout=NULL)
```

Явное объявление · строки 317–317

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-887098"></a>

## vrpn_Endpoint::finish_new_connection_setup

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 318 · prototype

```
int vrpn_Endpoint::finish_new_connection_setup(void)
```

Явное объявление · строки 318–318

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-887099"></a>

## vrpn_Endpoint::drop_connection

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 320 · prototype

```
void vrpn_Endpoint::drop_connection(void)
```

Явное объявление · строки 320–320

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-887100"></a>

## vrpn_Endpoint::clearBuffers

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 325 · prototype

```
void vrpn_Endpoint::clearBuffers(void)
```

Явное объявление · строки 325–325

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-887101"></a>

## vrpn_Endpoint::pack_sender_description

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 329 · prototype

```
int vrpn_Endpoint::pack_sender_description(vrpn_int32 which)
```

Реализация для этой записи пока не установлена.

<a id="sym-887102"></a>

## vrpn_Endpoint::pack_type_description

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 332 · prototype

```
int vrpn_Endpoint::pack_type_description(vrpn_int32 which)
```

Реализация для этой записи пока не установлена.

<a id="sym-887103"></a>

## vrpn_Endpoint::setLogNames

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 359 · prototype

```
void vrpn_Endpoint::setLogNames(const char * inName,const char * outName)
```

Реализация для этой записи пока не установлена.

<a id="sym-887104"></a>

## vrpn_Endpoint::openLogs

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 360 · prototype

```
int vrpn_Endpoint::openLogs(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887105"></a>

## vrpn_Endpoint::handle_sender_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 368 · prototype

```
int VRPN_CALLBACK vrpn_Endpoint::handle_sender_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887106"></a>

## vrpn_Endpoint::handle_type_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 370 · prototype

```
int VRPN_CALLBACK vrpn_Endpoint::handle_type_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887107"></a>

## vrpn_Endpoint::setConnection

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 376 · function

```
void vrpn_Endpoint::setConnection(vrpn_Connection * conn)
```

Выполняет присваивание d_parent из conn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 376–376

```
376 Записывает в d_parent значение conn
```

<a id="sym-887108"></a>

## vrpn_Endpoint::getConnection

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 377 · function

```
vrpn_Connection * vrpn_Endpoint::getConnection()
```

AST · строки 377–377

```
377 Возвращает d_parent
```

<a id="sym-887109"></a>

## vrpn_Endpoint::dispatch

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 381 · prototype

```
int vrpn_Endpoint::dispatch(vrpn_int32 type,vrpn_int32 sender,timeval time,vrpn_uint32 payload_len,char * bufptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-887110"></a>

## vrpn_Endpoint::tryToMarshall

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 384 · prototype

```
int vrpn_Endpoint::tryToMarshall(char * outbuf,vrpn_int32 & buflen,vrpn_int32 & numOut,vrpn_uint32 len,timeval time,vrpn_int32 type,vrpn_int32 sender,const char * buffer,vrpn_uint32 classOfService)
```

Реализация для этой записи пока не установлена.

<a id="sym-887111"></a>

## vrpn_Endpoint::marshall_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 392 · prototype

```
int vrpn_Endpoint::marshall_message(char * outbuf,vrpn_uint32 outbuf_size,vrpn_uint32 initial_out,vrpn_uint32 len,struct timeval time,vrpn_int32 type,vrpn_int32 sender,const char * buffer,vrpn_uint32 sequenceNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-887112"></a>

## vrpn_Endpoint_IP::vrpn_Endpoint_IP

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 424 · prototype

```
vrpn_Endpoint_IP::vrpn_Endpoint_IP(vrpn_TypeDispatcher * dispatcher,vrpn_int32 * connectedEndpointCounter)
```

Вхождение вызова · строки 424–425

```
424 В теле другой функции вызывается vrpn_Endpoint_IP(vrpn_TypeDispatcher *dispatcher, vrpn_int32 *connectedEndpointCounter). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887113"></a>

## vrpn_Endpoint_IP::~vrpn_Endpoint_IP

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 426 · prototype

```
vrpn_Endpoint_IP::~vrpn_Endpoint_IP(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887114"></a>

## vrpn_Endpoint_IP::doing_okay

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 430 · prototype

```
vrpn_bool vrpn_Endpoint_IP::doing_okay(void) const
```

Комментарий исходника

```
@name Accessors
@{
```

<a id="sym-887115"></a>

## vrpn_Endpoint_IP::outbound_udp_open

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 433 · prototype

```
vrpn_bool vrpn_Endpoint_IP::outbound_udp_open(void) const
```

Комментарий исходника

```
True if the UDP outbound is open, False if not.
```

<a id="sym-887116"></a>

## vrpn_Endpoint_IP::tcp_outbuf_size

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 435 · prototype

```
vrpn_int32 vrpn_Endpoint_IP::tcp_outbuf_size(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-887117"></a>

## vrpn_Endpoint_IP::udp_outbuf_size

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 436 · prototype

```
vrpn_int32 vrpn_Endpoint_IP::udp_outbuf_size(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-887118"></a>

## vrpn_Endpoint_IP::init

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 442 · prototype

```
void vrpn_Endpoint_IP::init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887119"></a>

## vrpn_Endpoint_IP::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 444 · prototype

```
int vrpn_Endpoint_IP::mainloop(timeval * timeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-887120"></a>

## vrpn_Endpoint_IP::pack_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 450 · prototype

```
int vrpn_Endpoint_IP::pack_message(vrpn_uint32 len,struct timeval time,vrpn_int32 type,vrpn_int32 sender,const char * buffer,vrpn_uint32 class_of_service)
```

Комментарий исходника

```
@brief Pack a message that will be sent the next time mainloop() is
called.

Turn off the RELIABLE flag if you want low-latency (UDP) send.
```

<a id="sym-887121"></a>

## vrpn_Endpoint_IP::send_pending_reports

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 458 · prototype

```
int vrpn_Endpoint_IP::send_pending_reports(void)
```

Комментарий исходника

```
@brief send pending report, clear the buffer.

This function was protected, now is public, so we can use it
to send out intermediate results without calling mainloop
```

<a id="sym-887122"></a>

## vrpn_Endpoint_IP::pack_udp_description

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 460 · prototype

```
int vrpn_Endpoint_IP::pack_udp_description(int portno)
```

Реализация для этой записи пока не установлена.

<a id="sym-887123"></a>

## vrpn_Endpoint_IP::handle_tcp_messages

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 462 · prototype

```
int vrpn_Endpoint_IP::handle_tcp_messages(const timeval * timeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-887124"></a>

## vrpn_Endpoint_IP::handle_udp_messages

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 463 · prototype

```
int vrpn_Endpoint_IP::handle_udp_messages(const timeval * timeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-887125"></a>

## vrpn_Endpoint_IP::connect_tcp_to

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 465 · prototype

```
int vrpn_Endpoint_IP::connect_tcp_to(const char * msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-887126"></a>

## vrpn_Endpoint_IP::connect_tcp_to

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 466 · prototype

```
int vrpn_Endpoint_IP::connect_tcp_to(const char * addr,int port)
```

Реализация для этой записи пока не установлена.

<a id="sym-887127"></a>

## vrpn_Endpoint_IP::connect_udp_to

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 469 · prototype

```
int vrpn_Endpoint_IP::connect_udp_to(const char * addr,int port)
```

Комментарий исходника

```
< Connects d_tcpSocket to the specified address (msg = "IP port");
< sets status to COOKIE_PENDING;  returns 0 on success, -1 on failure
```

<a id="sym-887128"></a>

## vrpn_Endpoint_IP::set_tcp_outbuf_size

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 474 · prototype

```
vrpn_int32 vrpn_Endpoint_IP::set_tcp_outbuf_size(vrpn_int32 bytecount)
```

Реализация для этой записи пока не установлена.

<a id="sym-887129"></a>

## vrpn_Endpoint_IP::setup_new_connection

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 476 · prototype

```
int vrpn_Endpoint_IP::setup_new_connection(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887130"></a>

## vrpn_Endpoint_IP::poll_for_cookie

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 480 · prototype

```
void vrpn_Endpoint_IP::poll_for_cookie(const timeval * timeout=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-887131"></a>

## vrpn_Endpoint_IP::finish_new_connection_setup

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 481 · prototype

```
int vrpn_Endpoint_IP::finish_new_connection_setup(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887132"></a>

## vrpn_Endpoint_IP::drop_connection

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 483 · prototype

```
void vrpn_Endpoint_IP::drop_connection(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887133"></a>

## vrpn_Endpoint_IP::clearBuffers

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 488 · prototype

```
void vrpn_Endpoint_IP::clearBuffers(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887134"></a>

## vrpn_Endpoint_IP::setNICaddress

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 492 · prototype

```
void vrpn_Endpoint_IP::setNICaddress(const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-887135"></a>

## vrpn_Endpoint_IP::getOneTCPMessage

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 525 · prototype

```
int vrpn_Endpoint_IP::getOneTCPMessage(int fd,char * buf,size_t buflen)
```

Реализация для этой записи пока не установлена.

<a id="sym-887136"></a>

## vrpn_Endpoint_IP::getOneUDPMessage

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 526 · prototype

```
int vrpn_Endpoint_IP::getOneUDPMessage(char * buf,size_t buflen)
```

Реализация для этой записи пока не установлена.

<a id="sym-887137"></a>

## vrpn_Connection::vrpn_Connection

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 569 · prototype

```
vrpn_Connection::vrpn_Connection(const char * local_in_logfile_name,const char * local_out_logfile_name,vrpn_EndpointAllocator epa=allocateEndpoint)
```

Комментарий исходника

```
Constructor for server connection.  This cannot be called
directly any more because vrpn_Connection is an abstract base
class.  Call vrpn_create_server_connection() to make a server
of arbitrary type based on a name.
```

<a id="sym-887138"></a>

## vrpn_Connection::vrpn_Connection

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 576 · prototype

```
vrpn_Connection::vrpn_Connection(const char * local_in_logfile_name,const char * local_out_logfile_name,const char * remote_in_logfile_name,const char * remote_out_logfile_name,vrpn_EndpointAllocator epa=allocateEndpoint)
```

Комментарий исходника

```
Constructor for client connection.  This cannot be called
directly because vrpn_Connection is an abstract base class.
Call vrpn_get_connection_by_name() to create a client connection.
```

<a id="sym-887139"></a>

## vrpn_Connection::~vrpn_Connection

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 583 · prototype

```
vrpn_Connection::~vrpn_Connection(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887140"></a>

## vrpn_Connection::doing_okay

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 586 · prototype

```
vrpn_bool vrpn_Connection::doing_okay(void) const
```

Комментарий исходника

```
Returns vrpn_true if the connection is okay, vrpn_false if not
```

<a id="sym-887141"></a>

## vrpn_Connection::connected

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 591 · prototype

```
vrpn_bool vrpn_Connection::connected(void) const
```

Комментарий исходника

```
Returns vrpn_true if the connection has been established, vrpn_false if
not
(For a networkless connection, this is equivalent to doing_okay()).
```

<a id="sym-887142"></a>

## vrpn_Connection::get_log_names

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 599 · prototype

```
void vrpn_Connection::get_log_names(char ** local_in_logname,char ** local_out_logname,char ** remote_in_logname,char ** remote_out_logname)
```

Комментарий исходника

```
This function returns the logfile names of this connection in
the parameters.  It will allocate memory for the name of each
log file in use.  If no logging of a particular type is happening,
then *(X_Y_logname) will be set to NULL.
IMPORTANT:  code calling this function is responsible for freeing
the memory allocated for these strings.
```

<a id="sym-887143"></a>

## vrpn_Connection::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 609 · prototype

```
int vrpn_Connection::mainloop(const struct timeval * timeout=NULL)
```

Явное объявление · строки 609–609

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-887144"></a>

## vrpn_Connection::register_sender

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 613 · prototype

```
vrpn_int32 vrpn_Connection::register_sender(const char * name)
```

Комментарий исходника

```
Get a token to use for the string name of the sender or type.
Remember to check for -1 meaning failure.
```

<a id="sym-887145"></a>

## vrpn_Connection::register_message_type

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 614 · prototype

```
vrpn_int32 vrpn_Connection::register_message_type(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-887146"></a>

## vrpn_Connection::register_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 621 · prototype

```
int vrpn_Connection::register_handler(vrpn_int32 type,vrpn_MESSAGEHANDLER handler,void * userdata,vrpn_int32 sender=vrpn_ANY_SENDER)
```

Комментарий исходника

```
Set up (or remove) a handler for a message of a given type.
Optionally, specify which sender to handle messages from.
Handlers will be called during mainloop().
Your handler should return 0 or a communication error is assumed
and the connection will be shut down.
```

<a id="sym-887147"></a>

## vrpn_Connection::unregister_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 624 · prototype

```
int vrpn_Connection::unregister_handler(vrpn_int32 type,vrpn_MESSAGEHANDLER handler,void * userdata,vrpn_int32 sender=vrpn_ANY_SENDER)
```

Реализация для этой записи пока не установлена.

<a id="sym-887148"></a>

## vrpn_Connection::pack_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 630 · prototype

```
int vrpn_Connection::pack_message(vrpn_uint32 len,struct timeval time,vrpn_int32 type,vrpn_int32 sender,const char * buffer,vrpn_uint32 class_of_service)
```

Комментарий исходника

```
Pack a message that will be sent the next time mainloop() is called.
Turn off the RELIABLE flag if you want low-latency (UDP) send.
```

<a id="sym-887149"></a>

## vrpn_Connection::send_pending_reports

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 637 · prototype

```
int vrpn_Connection::send_pending_reports(void)
```

Явное объявление · строки 637–637

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-887150"></a>

## vrpn_Connection::time_since_connection_open

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 641 · prototype

```
int vrpn_Connection::time_since_connection_open(struct timeval * elapsed_time)
```

Комментарий исходника

```
Returns the time since the connection opened.
Some subclasses may redefine time.
```

<a id="sym-887151"></a>

## vrpn_Connection::get_time

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 645 · prototype

```
timeval vrpn_Connection::get_time()
```

Комментарий исходника

```
returns the current time in the connection (since the epoch -- UTC
time).
```

<a id="sym-887152"></a>

## vrpn_Connection::sender_name

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 650 · prototype

```
const char * vrpn_Connection::sender_name(vrpn_int32 sender)
```

Комментарий исходника

```
Returns the name of the specified sender/type, or NULL
if the parameter is invalid.  Only works for user
messages (type >= 0).
```

<a id="sym-887153"></a>

## vrpn_Connection::message_type_name

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 651 · prototype

```
const char * vrpn_Connection::message_type_name(vrpn_int32 type)
```

Реализация для этой записи пока не установлена.

<a id="sym-887154"></a>

## vrpn_Connection::register_log_filter

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 660 · prototype

```
int vrpn_Connection::register_log_filter(vrpn_LOGFILTER filter,void * userdata)
```

Комментарий исходника

```
@brief Sets up a filter function for logging.
Any user message to be logged is first passed to this function,
and will only be logged if the function returns zero (XXX).
NOTE:  this only affects local logging - remote logging
is unfiltered!  Only user messages are filtered;  all system
messages are logged.
Returns nonzero on failure.
```

<a id="sym-887155"></a>

## vrpn_Connection::save_log_so_far

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 663 · prototype

```
int vrpn_Connection::save_log_so_far()
```

Комментарий исходника

```
Save any messages on any endpoints which have been logged so far.
```

<a id="sym-887156"></a>

## vrpn_Connection::get_File_Connection

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 667 · prototype

```
vrpn_File_Connection * vrpn_Connection::get_File_Connection(void)
```

Комментарий исходника

```
vrpn_File_Connection implements this as "return this" so it
can be used to detect a File_Connection and get the pointer for it
```

<a id="sym-887157"></a>

## vrpn_Connection::Jane_stop_this_crazy_thing

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 689 · function

```
void vrpn_Connection::Jane_stop_this_crazy_thing(vrpn_uint32 stop_looking_after)
```

Выполняет присваивание d_stop_processing_messages_after из stop_looking_after. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 689–692

```
691 Записывает в d_stop_processing_messages_after значение stop_looking_after
```

<a id="sym-887158"></a>

## vrpn_Connection::get_Jane_value

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 693 · function

```
vrpn_uint32 vrpn_Connection::get_Jane_value(void)
```

AST · строки 693–696

```
695 Возвращает d_stop_processing_messages_after
```

<a id="sym-887159"></a>

## vrpn_Connection::allocateEndpoint

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 711 · prototype

```
vrpn_Endpoint_IP * vrpn_Connection::allocateEndpoint(vrpn_Connection *,vrpn_int32 * connectedEC)
```

Комментарий исходника

```
Redefining this and passing it to constructors
allows a subclass to use a different subclass of Endpoint.
It should do NOTHING but return an endpoint
of the appropriate class;  it may not access subclass data,
since it'll be called from a constructor
```

<a id="sym-887160"></a>

## vrpn_Connection::handle_log_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 739 · prototype

```
int VRPN_CALLBACK vrpn_Connection::handle_log_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887161"></a>

## vrpn_Connection::handle_disconnect_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 741 · prototype

```
int VRPN_CALLBACK vrpn_Connection::handle_disconnect_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887162"></a>

## vrpn_Connection::init

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 745 · prototype

```
void vrpn_Connection::init(vrpn_EndpointAllocator epa)
```

Реализация для этой записи пока не установлена.

<a id="sym-887163"></a>

## vrpn_Connection::delete_endpoint

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 748 · prototype

```
int vrpn_Connection::delete_endpoint(vrpn_Endpoint * endpoint)
```

Реализация для этой записи пока не установлена.

<a id="sym-887164"></a>

## vrpn_Connection::compact_endpoints

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 749 · prototype

```
int vrpn_Connection::compact_endpoints(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887165"></a>

## vrpn_Connection::pack_sender_description

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 751 · prototype

```
int vrpn_Connection::pack_sender_description(vrpn_int32 which)
```

Реализация для этой записи пока не установлена.

<a id="sym-887166"></a>

## vrpn_Connection::pack_type_description

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 754 · prototype

```
int vrpn_Connection::pack_type_description(vrpn_int32 which)
```

Реализация для этой записи пока не установлена.

<a id="sym-887167"></a>

## vrpn_Connection::do_callbacks_for

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 757 · prototype

```
int vrpn_Connection::do_callbacks_for(vrpn_int32 type,vrpn_int32 sender,struct timeval time,vrpn_uint32 len,const char * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-887168"></a>

## vrpn_Connection::message_type_is_registered

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 762 · prototype

```
int vrpn_Connection::message_type_is_registered(const char *) const
```

Комментарий исходника

```
Returns message type ID, or -1 if unregistered
```

<a id="sym-887169"></a>

## vrpn_Connection::addReference

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 770 · prototype

```
void vrpn_Connection::addReference()
```

Реализация для этой записи пока не установлена.

<a id="sym-887170"></a>

## vrpn_Connection::removeReference

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 771 · prototype

```
void vrpn_Connection::removeReference()
```

Реализация для этой записи пока не установлена.

<a id="sym-887171"></a>

## vrpn_Connection::setAutoDeleteStatus

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 788 · function

```
void vrpn_Connection::setAutoDeleteStatus(bool setvalue)
```

Выполняет присваивание d_autoDeleteStatus из setvalue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 788–788

```
788 Записывает в d_autoDeleteStatus значение setvalue
```

<a id="sym-887172"></a>

## vrpn_Connection::doSystemCallbacksFor

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 802 · prototype

```
int vrpn_Connection::doSystemCallbacksFor(vrpn_HANDLERPARAM,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-887173"></a>

## vrpn_Connection::updateEndpoints

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 820 · prototype

```
void vrpn_Connection::updateEndpoints(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887174"></a>

## vrpn_Connection_IP::vrpn_Connection_IP

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 842 · prototype

```
vrpn_Connection_IP::vrpn_Connection_IP(const char * server_name,int port=vrpn_DEFAULT_LISTEN_PORT_NO,const char * local_in_logfile_name=NULL,const char * local_out_logfile_name=NULL,const char * remote_in_logfile_name=NULL,const char * remote_out_logfile_name=NULL,const char * NIC_IPaddress=NULL,vrpn_EndpointAllocator epa=allocateEndpoint)
```

Комментарий исходника

```
Make a client connection.  To access this from user code,
call vrpn_get_connection_by_name().
Create a connection -  if server_name is not a file: name,
makes an SDI-like connection to the named remote server
(otherwise functions as a non-networked messaging hub).
Port less than zero forces default.
Currently, server_name is an extended URL that defaults
to VRPN connections at the port, but can be file:: to read
from a file.  Other extensions should maintain this, so
that VRPN uses URLs to name things that are to be connected
to.
```

<a id="sym-887175"></a>

## vrpn_Connection_IP::vrpn_Connection_IP

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 855 · prototype

```
vrpn_Connection_IP::vrpn_Connection_IP(unsigned short listen_port_no=vrpn_DEFAULT_LISTEN_PORT_NO,const char * local_in_logfile_name=NULL,const char * local_out_logfile_name=NULL,const char * NIC_IPaddress=NULL,vrpn_Endpoint_IP * (* epa)(vrpn_Connection *,vrpn_int32 *)=allocateEndpoint)
```

Комментарий исходника

```
Make a server that listens for client connections.
DEPRECATED: Call vrpn_create_server_connection() with the
NIC name and port number you want.
```

<a id="sym-887176"></a>

## vrpn_Connection_IP::~vrpn_Connection_IP

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 863 · prototype

```
vrpn_Connection_IP::~vrpn_Connection_IP(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887177"></a>

## vrpn_Connection_IP::connect_to_client

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 867 · prototype

```
int vrpn_Connection_IP::connect_to_client(const char * machine,int port)
```

Комментарий исходника

```
This is similar to check connection except that it can be
used to receive requests from before a server starts up
```

<a id="sym-887178"></a>

## vrpn_Connection_IP::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 876 · prototype

```
int vrpn_Connection_IP::mainloop(const struct timeval * timeout=NULL)
```

Комментарий исходника

```
Call each time through program main loop to handle receiving any
incoming messages and sending any packed messages.
Returns -1 when connection dropped due to error, 0 otherwise.
(only returns -1 once per connection drop).
Optional argument is TOTAL time to block on select() calls;
there may be multiple calls to select() per call to mainloop(),
and this timeout will be divided evenly between them.
```

<a id="sym-887179"></a>

## vrpn_Connection_IP::handle_UDP_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 903 · prototype

```
int VRPN_CALLBACK vrpn_Connection_IP::handle_UDP_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887180"></a>

## vrpn_Connection_IP::init

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 906 · prototype

```
void vrpn_Connection_IP::init(void)
```

Комментарий исходника

```
@brief Called by all constructors
```

<a id="sym-887181"></a>

## vrpn_Connection_IP::send_pending_reports

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 912 · prototype

```
int vrpn_Connection_IP::send_pending_reports(void)
```

Комментарий исходника

```
@brief send pending report, clear the buffer.

This function was protected, now is public, so we can use it
to send out intermediate results without calling mainloop
```

<a id="sym-887182"></a>

## vrpn_Connection_IP::server_check_for_incoming_connections

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 918 · prototype

```
void vrpn_Connection_IP::server_check_for_incoming_connections(const struct timeval * timeout=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-887183"></a>

## vrpn_Connection_IP::handle_connection

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 923 · prototype

```
void vrpn_Connection_IP::handle_connection(vrpn_Endpoint * endpoint)
```

Комментарий исходника

```
This routine is called by a server-side connection when a
new connection has just been established, and the tcp port
has been connected to it.
```

<a id="sym-887184"></a>

## vrpn_Connection_IP::drop_connection

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 928 · prototype

```
void vrpn_Connection_IP::drop_connection(vrpn_Endpoint * endpoint)
```

Комментарий исходника

```
Drops the connection with the given, non-NULL endpoint.  Depending on if
we're a server or a client, this may result in the endpoints needing
compacting once you're no longer iterating on the endpoint container.
```

<a id="sym-887185"></a>

## vrpn_Connection_IP::drop_connection_and_compact

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 933 · prototype

```
void vrpn_Connection_IP::drop_connection_and_compact(vrpn_Endpoint * endpoint)
```

Комментарий исходника

```
Like drop_connection, except it includes the call to compact the
endpoints. Only safe to call if you can guarantee no iterators are open
to the container, since compact invalidates them.
```

<a id="sym-887186"></a>

## vrpn_Connection_Loopback::vrpn_Connection_Loopback

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 951 · prototype

```
vrpn_Connection_Loopback::vrpn_Connection_Loopback()
```

Комментарий исходника

```
Make a client connection.  To access this from user code,
call vrpn_create_server_connection() with a service name
of 'loopback:'.
For now, we don't enable logging on a Loopback connection.
```

<a id="sym-887187"></a>

## vrpn_Connection_Loopback::~vrpn_Connection_Loopback

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 954 · prototype

```
vrpn_Connection_Loopback::~vrpn_Connection_Loopback(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887188"></a>

## vrpn_Connection_Loopback::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 962 · prototype

```
int vrpn_Connection_Loopback::mainloop(const struct timeval * timeout=NULL)
```

Комментарий исходника

```
Call each time through program main loop to handle receiving any
incoming messages and sending any packed messages.
Returns -1 on error, 0 otherwise.
Optional argument is TOTAL time to block on select() calls;
there may be multiple calls to select() per call to mainloop(),
and this timeout will be divided evenly between them.
```

<a id="sym-887189"></a>

## vrpn_Connection_Loopback::doing_okay

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 965 · function

```
vrpn_bool vrpn_Connection_Loopback::doing_okay(void) const
```

AST · строки 965–965

```
965 Возвращает vrpn_true
```

<a id="sym-887190"></a>

## vrpn_Connection_Loopback::connected

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 970 · function

```
vrpn_bool vrpn_Connection_Loopback::connected(void) const
```

AST · строки 970–970

```
970 Возвращает vrpn_true
```

<a id="sym-887191"></a>

## vrpn_Connection_Loopback::send_pending_reports

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 982 · function

```
int vrpn_Connection_Loopback::send_pending_reports(void)
```

AST · строки 982–982

```
982 Возвращает 0
```

<a id="sym-887192"></a>

## vrpn_get_connection_by_name

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 994 · prototype

```
VRPN_API vrpn_Connection * vrpn_get_connection_by_name(const char * cname,const char * local_in_logfile_name=NULL,const char * local_out_logfile_name=NULL,const char * remote_in_logfile_name=NULL,const char * remote_out_logfile_name=NULL,const char * NIC_IPaddress=NULL,bool force_reopen=false)
```

Комментарий исходника

```
@brief Create a client connection of arbitrary type (VRPN UDP/TCP, TCP,
File, Loopback, MPI).

WARNING:  May not be thread safe.
If no IP address for the NIC to use is specified, uses the default
NIC.  If the force_reopen flag is set, a new connection will be
made even if there was already one to that server.
When done with the object, call removeReference() on it (which will
delete it if there are no other references).
```

<a id="sym-887193"></a>

## vrpn_create_server_connection

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 1018 · prototype

```
VRPN_API vrpn_Connection * vrpn_create_server_connection(const char * cname,const char * local_in_logfile_name=NULL,const char * local_out_logfile_name=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-887194"></a>

## vrpn_create_server_connection

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 1027 · function

```
VRPN_API vrpn_Connection * vrpn_create_server_connection(int port=vrpn_DEFAULT_LISTEN_PORT_NO,const char * local_in_logfile_name=NULL,const char * local_out_logfile_name=NULL,const char * NIC_NAME=NULL)
```

AST · строки 1027–1041

```
1032 Объявляет — char name[256];
1033 Если (NIC_NAME == NULL)
1034   Вызывает sprintf(name, ":%d", port)
1036 Иначе
1037   Вызывает sprintf(name, "%s:%d", NIC_NAME, port)
1039 Возвращает vrpn_create_server_connection(name, local_in_logfile_name, local_out_logfile_name)
```

<a id="sym-887195"></a>

## vrpn_copy_service_name

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 1047 · prototype

```
VRPN_API char * vrpn_copy_service_name(const char * fullname)
```

Комментарий исходника

```
@name Utility routines to parse names (<service>@<location specifier>)
Both return new char [], and it is the caller's responsibility
to delete this memory!
@{
```

<a id="sym-887196"></a>

## vrpn_copy_service_location

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 1048 · prototype

```
VRPN_API char * vrpn_copy_service_location(const char * fullname)
```

Реализация для этой записи пока не установлена.

<a id="sym-887197"></a>

## vrpn_copy_file_name

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 1058 · prototype

```
VRPN_API char * vrpn_copy_file_name(const char * filespecifier)
```

Комментарий исходника

```
@brief Utility routines to parse file specifiers FROM service locations

file:<filename>

file://<hostname>/<filename>

file:///<filename>
```

<a id="sym-887198"></a>

## vrpn_copy_machine_name

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 1075 · prototype

```
VRPN_API char * vrpn_copy_machine_name(const char * hostspecifier)
```

Комментарий исходника

```
@name Utility routines to parse host specifiers FROM service locations

<hostname>

<hostname>:<port number>

x-vrpn://<hostname>

x-vrpn://<hostname>:<port number>

x-vrsh://<hostname>/<server program>,<comma-separated server arguments>

The caller is responsible for calling delete [] on the returned character
pointer if it is not NULL.
@{
```

<a id="sym-887199"></a>

## vrpn_get_port_number

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 1076 · prototype

```
VRPN_API int vrpn_get_port_number(const char * hostspecifier)
```

Реализация для этой записи пока не установлена.

<a id="sym-887200"></a>

## vrpn_copy_rsh_program

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 1077 · prototype

```
VRPN_API char * vrpn_copy_rsh_program(const char * hostspecifier)
```

Реализация для этой записи пока не установлена.

<a id="sym-887201"></a>

## vrpn_copy_rsh_arguments

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 1078 · prototype

```
VRPN_API char * vrpn_copy_rsh_arguments(const char * hostspecifier)
```

Реализация для этой записи пока не установлена.

<a id="sym-887202"></a>

## vrpn_set_service_name

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 1082 · prototype

```
char * vrpn_set_service_name(const char * specifier,const char * newServiceName)
```

Комментарий исходника

```
@brief Utility routine to rename the service name of a given host specifier.
```

<a id="sym-887203"></a>

## check_vrpn_cookie

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 1089 · prototype

```
VRPN_API int check_vrpn_cookie(const char * buffer)
```

Комментарий исходника

```
Checks the buffer to see if it is a valid VRPN header cookie.
Returns -1 on total mismatch,
1 on minor version mismatch or other acceptable difference,
and 0 on exact match.
@{
```

<a id="sym-887204"></a>

## check_vrpn_file_cookie

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 1090 · prototype

```
VRPN_API int check_vrpn_file_cookie(const char * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-887205"></a>

## vrpn_cookie_size

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 1095 · prototype

```
VRPN_API size_t vrpn_cookie_size(void)
```

Комментарий исходника

```
@brief Returns the size of the magic cookie buffer, plus any alignment
overhead.
```

<a id="sym-887206"></a>

## write_vrpn_cookie

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 1097 · prototype

```
VRPN_API int write_vrpn_cookie(char * buffer,size_t length,long remote_log_mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-887207"></a>

## vrpn_noint_block_write

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 1105 · prototype

```
int VRPN_API vrpn_noint_block_write(int outfile,const char buffer[],size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-887208"></a>

## vrpn_noint_block_read

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 1106 · prototype

```
int VRPN_API vrpn_noint_block_read(int infile,char buffer[],size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-887209"></a>

## vrpn_noint_select

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 1107 · prototype

```
int VRPN_API vrpn_noint_select(int width,fd_set * readfds,fd_set * writefds,fd_set * exceptfds,struct timeval * timeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-887210"></a>

## vrpn_noint_block_write

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 1111 · prototype

```
int VRPN_API vrpn_noint_block_write(SOCKET outsock,char * buffer,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-887211"></a>

## vrpn_noint_block_read

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 1112 · prototype

```
int VRPN_API vrpn_noint_block_read(SOCKET insock,char * buffer,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-887212"></a>

## vrpn_ConnectionManager::~vrpn_ConnectionManager

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 1141 · prototype

```
vrpn_ConnectionManager::~vrpn_ConnectionManager(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887213"></a>

## vrpn_ConnectionManager::instance

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 1148 · prototype

```
vrpn_ConnectionManager & vrpn_ConnectionManager::instance(void)
```

Комментарий исходника

```
@brief The only way to get access to an instance of this class.
Guarantees that there is only one, global object.
Also guarantees that it will be constructed the first time
this function is called, and (hopefully?) destructed when
the program terminates.
```

<a id="sym-887214"></a>

## vrpn_ConnectionManager::addConnection

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 1153 · prototype

```
void vrpn_ConnectionManager::addConnection(vrpn_Connection *,const char * name)
```

Комментарий исходника

```
NB implementation is not particularly efficient;  we expect
to have O(10) connections, not O(1000).
@{
```

<a id="sym-887215"></a>

## vrpn_ConnectionManager::deleteConnection

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 1154 · prototype

```
void vrpn_ConnectionManager::deleteConnection(vrpn_Connection *)
```

Реализация для этой записи пока не установлена.

<a id="sym-887216"></a>

## vrpn_ConnectionManager::getByName

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 1159 · prototype

```
vrpn_Connection * vrpn_ConnectionManager::getByName(const char * name)
```

Комментарий исходника

```
Searches through d_kcList but NOT d_anonList
(Connections constructed with no name)
```

<a id="sym-887217"></a>

## vrpn_ConnectionManager::vrpn_ConnectionManager

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 1177 · prototype

```
vrpn_ConnectionManager::vrpn_ConnectionManager(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887218"></a>

## vrpn_ConnectionManager::vrpn_ConnectionManager

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 1180 · prototype

```
vrpn_ConnectionManager::vrpn_ConnectionManager(const vrpn_ConnectionManager &)
```

Комментарий исходника

```
@brief copy constructor undefined to prevent instantiations
```

<a id="sym-887219"></a>

## vrpn_ConnectionManager::deleteConnection

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Connection.h, строка 1182 · prototype

```
void vrpn_ConnectionManager::deleteConnection(vrpn_Connection *,knownConnection **)
```

Реализация для этой записи пока не установлена.

<a id="sym-887220"></a>

## vrpn_Dial::vrpn_Dial

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Dial.h, строка 23 · prototype

```
vrpn_Dial::vrpn_Dial(const char * name,vrpn_Connection * c=NULL)
```

Вхождение вызова · строки 23–23

```
23 В теле другой функции вызывается vrpn_Dial(const char *name, vrpn_Connection *c = NULL). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887221"></a>

## vrpn_Dial::register_types

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Dial.h, строка 31 · prototype

```
int vrpn_Dial::register_types(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887222"></a>

## vrpn_Dial::encode_to

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Dial.h, строка 32 · prototype

```
vrpn_int32 vrpn_Dial::encode_to(char * buf,vrpn_int32 buflen,vrpn_int32 dial,vrpn_float64 delta)
```

Реализация для этой записи пока не установлена.

<a id="sym-887223"></a>

## vrpn_Dial::report_changes

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Dial.h, строка 34 · prototype

```
void vrpn_Dial::report_changes(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887224"></a>

## vrpn_Dial::report

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Dial.h, строка 35 · prototype

```
void vrpn_Dial::report(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887225"></a>

## vrpn_Dial_Example_Server::vrpn_Dial_Example_Server

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Dial.h, строка 51 · prototype

```
vrpn_Dial_Example_Server::vrpn_Dial_Example_Server(const char * name,vrpn_Connection * c,vrpn_int32 numdials=1,vrpn_float64 spin_rate=1.0,vrpn_float64 update_rate=10.0)
```

Вхождение вызова · строки 51–54

```
51 В теле другой функции вызывается vrpn_Dial_Example_Server(const char *name, vrpn_Connection *c, vrpn_int32 numdials = 1, vrpn_float64 spin_rate = 1.0, vrpn_float64 update_rate = 10.0). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887226"></a>

## vrpn_Dial_Example_Server::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Dial.h, строка 55 · prototype

```
void vrpn_Dial_Example_Server::mainloop()
```

Реализация для этой записи пока не установлена.

<a id="sym-887227"></a>

## vrpn_Dial_Remote::vrpn_Dial_Remote

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Dial.h, строка 91 · prototype

```
vrpn_Dial_Remote::vrpn_Dial_Remote(const char * name,vrpn_Connection * c=NULL)
```

Комментарий исходника

```
The name of the device to connect to.
Optional argument to be used when the Remote MUST listen on
a connection that is already open.
```

<a id="sym-887228"></a>

## vrpn_Dial_Remote::~vrpn_Dial_Remote

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Dial.h, строка 92 · prototype

```
vrpn_Dial_Remote::~vrpn_Dial_Remote()
```

Реализация для этой записи пока не установлена.

<a id="sym-887229"></a>

## vrpn_Dial_Remote::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Dial.h, строка 95 · prototype

```
void vrpn_Dial_Remote::mainloop()
```

Комментарий исходника

```
This routine calls the mainloop of the connection it's on
```

<a id="sym-887230"></a>

## vrpn_Dial_Remote::register_change_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Dial.h, строка 98 · function

```
int vrpn_Dial_Remote::register_change_handler(void * userdata,vrpn_DIALCHANGEHANDLER handler)
```

Возвращает результат d_callback_list.register_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–102

```
101 Возвращает d_callback_list.register_handler(userdata, handler)
```

<a id="sym-887231"></a>

## vrpn_Dial_Remote::unregister_change_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Dial.h, строка 103 · function

```
int vrpn_Dial_Remote::unregister_change_handler(void * userdata,vrpn_DIALCHANGEHANDLER handler)
```

Возвращает результат d_callback_list.unregister_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–107

```
106 Возвращает d_callback_list.unregister_handler(userdata, handler)
```

<a id="sym-887232"></a>

## vrpn_Dial_Remote::handle_change_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Dial.h, строка 113 · prototype

```
int VRPN_CALLBACK vrpn_Dial_Remote::handle_change_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887233"></a>

## vrpn::EndpointContainer::EndpointContainer

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 71 · prototype

```
vrpn::EndpointContainer::EndpointContainer()
```

Комментарий исходника

```
@brief Constructor of empty container.
```

<a id="sym-887234"></a>

## vrpn::EndpointContainer::~EndpointContainer

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 74 · prototype

```
vrpn::EndpointContainer::~EndpointContainer()
```

Комментарий исходника

```
@brief Destructor - includes a call to clear()
```

<a id="sym-887235"></a>

## vrpn::EndpointContainer::clear

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 78 · prototype

```
void vrpn::EndpointContainer::clear()
```

Комментарий исходника

```
@brief Tells each held endpoint in turn to drop the connection then
deletes it
```

<a id="sym-887236"></a>

## vrpn::EndpointContainer::front

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 81 · function

```
pointer vrpn::EndpointContainer::front() const
```

Возвращает результат get_by_index с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает get_by_index(0)
```

<a id="sym-887237"></a>

## vrpn::EndpointContainer::acquire

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 86 · function

```
T * vrpn::EndpointContainer::acquire(T * endpoint)
```

AST · строки 86–90

```
88 Вызывает acquire_(endpoint)
89 Возвращает endpoint
```

<a id="sym-887238"></a>

## vrpn::EndpointContainer::compact

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 93 · prototype

```
void vrpn::EndpointContainer::compact()
```

[Разбор связанной реализации](symbols-0888.md#sym-887271)

Комментарий исходника

```
@brief Goes through and gets rid of the NULL entries.
```

<a id="sym-887239"></a>

## vrpn::EndpointContainer::full

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 96 · prototype

```
bool vrpn::EndpointContainer::full() const
```

Комментарий исходника

```
@brief Can we no longer accommodate a new endpoint?
```

<a id="sym-887240"></a>

## vrpn::EndpointContainer::is_valid

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 100 · prototype

```
bool vrpn::EndpointContainer::is_valid(size_type i) const
```

Комментарий исходника

```
@brief Checks to see if an index is both in-range and pointing to a
still-extant object
```

<a id="sym-887241"></a>

## vrpn::EndpointContainer::destroy

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 104 · prototype

```
bool vrpn::EndpointContainer::destroy(base_pointer endpoint)
```

Комментарий исходника

```
@brief Destroys the contained endpoint by address.
@return true if there was something for us to delete
```

<a id="sym-887242"></a>

## vrpn::EndpointContainer::get_by_index

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 106 · prototype

```
pointer vrpn::EndpointContainer::get_by_index(size_type i) const
```

Реализация для этой записи пока не установлена.

<a id="sym-887243"></a>

## vrpn::EndpointContainer::get_full_container_size

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 110 · prototype

```
size_type vrpn::EndpointContainer::get_full_container_size() const
```

Комментарий исходника

```
@brief Get size of container including NULL elements that haven't
been compacted yet.
```

<a id="sym-887244"></a>

## vrpn::EndpointContainer::begin

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 114 · prototype

```
iterator vrpn::EndpointContainer::begin() const
```

Комментарий исходника

```
@brief Get an iterator to the beginning that skips nulls.
Invalidated by compacting.
```

<a id="sym-887245"></a>

## vrpn::EndpointContainer::end

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 118 · prototype

```
iterator vrpn::EndpointContainer::end() const
```

Комментарий исходника

```
@brief Get an iterator suitable only for testing to see if we're
"done"
```

<a id="sym-887246"></a>

## vrpn::EndpointContainer::begin_

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 125 · function

```
raw_iterator vrpn::EndpointContainer::begin_()
```

Возвращает результат container_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает container_.begin()
```

<a id="sym-887247"></a>

## vrpn::EndpointContainer::begin_

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 126 · function

```
raw_const_iterator vrpn::EndpointContainer::begin_() const
```

Возвращает результат container_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает container_.begin()
```

<a id="sym-887248"></a>

## vrpn::EndpointContainer::end_

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 127 · function

```
raw_iterator vrpn::EndpointContainer::end_()
```

Возвращает результат container_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает container_.end()
```

<a id="sym-887249"></a>

## vrpn::EndpointContainer::end_

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 128 · function

```
raw_const_iterator vrpn::EndpointContainer::end_() const
```

Возвращает результат container_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–128

```
128 Возвращает container_.end()
```

<a id="sym-887250"></a>

## vrpn::EndpointContainer::acquire_

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 133 · prototype

```
void vrpn::EndpointContainer::acquire_(pointer endpoint)
```

Комментарий исходника

```
@}
@name Internal helper methods
@{
@brief Implementation of acquire for the stored pointer type.
```

<a id="sym-887251"></a>

## vrpn::EndpointContainer::compact_

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 135 · prototype

```
void vrpn::EndpointContainer::compact_()
```

Комментарий исходника

```
@brief Do actual compact once we've determined it's necessary.
```

<a id="sym-887252"></a>

## vrpn::EndpointIterator::EndpointIterator

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 175 · function

```
vrpn::EndpointIterator::EndpointIterator()
```

AST · строки 175–185

```
176 Инициализирует — : index_(0) , container_(NULL)
179 Вызывает VRPN_ASSERT_MSG(equal_to_default_(), "Default constructed value should be equal to " "default: verifies that 'equal_to_default_()' is " "equivalent to '*this == EndpointIterator()'")
183 Вызывает VRPN_ASSERT_MSG(!valid(), "Default constructed value should not be valid")
```

<a id="sym-887253"></a>

## vrpn::EndpointIterator::EndpointIterator

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 188 · function

```
vrpn::EndpointIterator::EndpointIterator(container_type & container)
```

AST · строки 188–195

```
189 Инициализирует — : index_(0) , container_(&container)
193 Вызывает skip_nulls_()
194 Вызывает VRPN_ECITERATOR_ASSERT_INVARIANT()
```

<a id="sym-887254"></a>

## vrpn::EndpointIterator::EndpointIterator

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 198 · function

```
vrpn::EndpointIterator::EndpointIterator(container_type & container,size_type index)
```

AST · строки 198–205

```
199 Инициализирует — : index_(index) , container_(&container)
203 Вызывает skip_nulls_()
204 Вызывает VRPN_ECITERATOR_ASSERT_INVARIANT()
```

<a id="sym-887255"></a>

## vrpn::EndpointIterator::valid

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 211 · function

```
bool vrpn::EndpointIterator::valid() const
```

AST · строки 211–214

```
213 Возвращает container_ && container_->is_valid(index_)
```

<a id="sym-887256"></a>

## vrpn::EndpointIterator::get_pointer

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 217 · function

```
pointer vrpn::EndpointIterator::get_pointer() const
```

AST · строки 217–223

```
219 Вызывает VRPN_ECITERATOR_ASSERT_INVARIANT()
222 Возвращает container_ ? (get_raw_()) : NULL
```

<a id="sym-887257"></a>

## vrpn::EndpointIterator::operator pointer

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 226 · function

```
vrpn::EndpointIterator::operator pointer() const
```

Границы Ctags · строки 226–230

```
228 Вызывает VRPN_ECITERATOR_ASSERT_INVARIANT()
229 Возвращает get_pointer()
```

<a id="sym-887258"></a>

## vrpn::EndpointIterator::operator ++

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 233 · function

```
type & vrpn::EndpointIterator::operator ++()
```

Границы Ctags · строки 233–249

```
237 Если (equal_to_default_())
240   Возвращает *this
245 Операция — index_++
246 Вызывает skip_nulls_()
247 Вызывает VRPN_ECITERATOR_ASSERT_INVARIANT()
248 Возвращает *this
```

<a id="sym-887259"></a>

## vrpn::EndpointIterator::operator ->

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 253 · function

```
pointer vrpn::EndpointIterator::operator ->() const
```

AST · строки 253–257

```
255 Вызывает VRPN_ECITERATOR_ASSERT_INVARIANT()
256 Возвращает get_pointer()
```

<a id="sym-887260"></a>

## vrpn::EndpointIterator::operator *

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 259 · function

```
reference vrpn::EndpointIterator::operator *() const
```

AST · строки 259–263

```
261 Вызывает VRPN_ECITERATOR_ASSERT_INVARIANT()
262 Возвращает *get_raw_()
```

<a id="sym-887261"></a>

## vrpn::EndpointIterator::operator ==

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 268 · function

```
bool vrpn::EndpointIterator::operator ==(type const & other) const
```

AST · строки 268–271

```
270 Возвращает (container_ == other.container_) && (index_ == other.index_)
```

<a id="sym-887262"></a>

## vrpn::EndpointIterator::operator !=

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 272 · function

```
bool vrpn::EndpointIterator::operator !=(type const & other) const
```

AST · строки 272–275

```
274 Возвращает (container_ != other.container_) || (index_ != other.index_)
```

<a id="sym-887263"></a>

## vrpn::EndpointIterator::equal_to_default_

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 279 · function

```
bool vrpn::EndpointIterator::equal_to_default_() const
```

AST · строки 279–282

```
281 Возвращает (NULL == container_) && (index_ == 0)
```

<a id="sym-887264"></a>

## vrpn::EndpointIterator::skip_nulls_

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 283 · function

```
void vrpn::EndpointIterator::skip_nulls_()
```

AST · строки 283–290

```
285 Цикл с условием — while (index_in_bounds_() && (get_raw_() == NULL))
286   Операция — index_++
289 Вызывает enforce_invariant_()
```

<a id="sym-887265"></a>

## vrpn::EndpointIterator::enforce_invariant_

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 293 · function

```
void vrpn::EndpointIterator::enforce_invariant_()
```

AST · строки 293–300

```
295 Если (!valid())
298   Записывает в *this значение type()
```

<a id="sym-887266"></a>

## vrpn::EndpointIterator::get_raw_

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 306 · function

```
pointer vrpn::EndpointIterator::get_raw_() const
```

Возвращает результат container_->get_by_index с аргументами index_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–306

```
306 Возвращает container_->get_by_index(index_)
```

<a id="sym-887267"></a>

## vrpn::EndpointIterator::index_in_bounds_

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 310 · function

```
bool vrpn::EndpointIterator::index_in_bounds_() const
```

AST · строки 310–313

```
312 Возвращает index_ < container_->get_full_container_size()
```

<a id="sym-887268"></a>

## vrpn::EndpointContainer::is_valid

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 323 · function

```
bool vrpn::EndpointContainer::is_valid(EndpointContainer::size_type i) const
```

AST · строки 323–326

```
325 Возвращает (i < get_full_container_size()) && (NULL != container_[i])
```

<a id="sym-887269"></a>

## vrpn::EndpointContainer::get_by_index

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 329 · function

```
EndpointContainer::pointer vrpn::EndpointContainer::get_by_index(size_type i) const
```

AST · строки 329–335

```
331 Если (!is_valid(i))
332   Возвращает NULL
334 Возвращает container_[i]
```

<a id="sym-887270"></a>

## vrpn::EndpointContainer::get_full_container_size

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 338 · function

```
EndpointContainer::size_type vrpn::EndpointContainer::get_full_container_size() const
```

Возвращает результат container_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–341

```
340 Возвращает container_.size()
```

<a id="sym-887271"></a>

## vrpn::EndpointContainer::compact

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 345 · function

```
void vrpn::EndpointContainer::compact()
```

AST · строки 345–350

```
347 Если (needsCompact_)
348   Вызывает compact_()
```

<a id="sym-887272"></a>

## vrpn::EndpointContainer::begin

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 352 · function

```
EndpointIterator vrpn::EndpointContainer::begin() const
```

Возвращает результат EndpointIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 352–355

```
354 Возвращает EndpointIterator(*this)
```

<a id="sym-887273"></a>

## vrpn::EndpointContainer::end

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_EndpointContainer.h, строка 357 · function

```
EndpointIterator vrpn::EndpointContainer::end() const
```

Возвращает результат EndpointIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–360

```
359 Возвращает EndpointIterator()
```

<a id="sym-887274"></a>

## vrpn_File_Connection::vrpn_File_Connection

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 75 · prototype

```
vrpn_File_Connection::vrpn_File_Connection(const char * station_name,const char * local_in_logfile_name=NULL,const char * local_out_logfile_name=NULL)
```

Вхождение вызова · строки 75–77

```
75 В теле другой функции вызывается vrpn_File_Connection(const char *station_name, const char *local_in_logfile_name = NULL, const char *local_out_logfile_name = NULL). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887275"></a>

## vrpn_File_Connection::~vrpn_File_Connection

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 78 · prototype

```
vrpn_File_Connection::~vrpn_File_Connection(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887276"></a>

## vrpn_File_Connection::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 80 · prototype

```
int vrpn_File_Connection::mainloop(const timeval * timeout=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-887277"></a>

## vrpn_File_Connection::time_since_connection_open

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 83 · prototype

```
int vrpn_File_Connection::time_since_connection_open(timeval * elapsed_time)
```

Комментарий исходника

```
returns the elapsed time in the file
```

<a id="sym-887278"></a>

## vrpn_File_Connection::get_time

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 86 · function

```
timeval vrpn_File_Connection::get_time()
```

AST · строки 86–86

```
86 Возвращает d_time
```

<a id="sym-887279"></a>

## vrpn_File_Connection::get_File_Connection

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 88 · prototype

```
vrpn_File_Connection * vrpn_File_Connection::get_File_Connection(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887280"></a>

## vrpn_File_Connection::send_pending_reports

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 91 · prototype

```
int vrpn_File_Connection::send_pending_reports(void)
```

Комментарий исходника

```
Pretend to send pending report, really just clear the buffer.
```

<a id="sym-887281"></a>

## vrpn_File_Connection::set_replay_rate

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 104 · function

```
void vrpn_File_Connection::set_replay_rate(vrpn_float32 rate)
```

Передаёт управление d_filetime_accum.set_replay_rate с аргументами rate. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает d_filetime_accum.set_replay_rate(rate)
```

<a id="sym-887282"></a>

## vrpn_File_Connection::get_replay_rate

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 109 · function

```
vrpn_float32 vrpn_File_Connection::get_replay_rate()
```

Возвращает результат d_filetime_accum.replay_rate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–109

```
109 Возвращает d_filetime_accum.replay_rate()
```

<a id="sym-887283"></a>

## vrpn_File_Connection::reset

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 113 · prototype

```
int vrpn_File_Connection::reset(void)
```

Комментарий исходника

```
resets to the beginning of the file
returns 0 on success
```

<a id="sym-887284"></a>

## vrpn_File_Connection::eof

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 116 · prototype

```
int vrpn_File_Connection::eof()
```

Комментарий исходника

```
returns 1 if we're at the end of file
```

<a id="sym-887285"></a>

## vrpn_File_Connection::play_to_time

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 120 · prototype

```
int vrpn_File_Connection::play_to_time(vrpn_float64 end_time)
```

Комментарий исходника

```
end_time for play_to_time() is an elapsed time
returns -1 on error or EOF, 0 on success
```

<a id="sym-887286"></a>

## vrpn_File_Connection::play_to_time

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 121 · prototype

```
int vrpn_File_Connection::play_to_time(timeval end_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-887287"></a>

## vrpn_File_Connection::play_to_filetime

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 126 · prototype

```
int vrpn_File_Connection::play_to_filetime(const timeval end_filetime)
```

Комментарий исходника

```
end_filetime is an absolute time, corresponding to the
timestamps of the entries in the file,
returns -1 on error or EOF, 0 on success
```

<a id="sym-887288"></a>

## vrpn_File_Connection::playone

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 129 · prototype

```
int vrpn_File_Connection::playone()
```

Комментарий исходника

```
plays the next entry, returns -1 or error or EOF, 0 otherwise
```

<a id="sym-887289"></a>

## vrpn_File_Connection::playone_to_filetime

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 133 · prototype

```
int vrpn_File_Connection::playone_to_filetime(timeval end_filetime)
```

Комментарий исходника

```
plays at most one entry, but won't play past end_filetime
returns 0 on success, 1 if at end_filetime, -1 on error or EOF
```

<a id="sym-887290"></a>

## vrpn_File_Connection::get_length

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 136 · prototype

```
timeval vrpn_File_Connection::get_length()
```

Комментарий исходника

```
returns the elapsed time of the file
```

<a id="sym-887291"></a>

## vrpn_File_Connection::get_length_secs

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 137 · prototype

```
double vrpn_File_Connection::get_length_secs()
```

Реализация для этой записи пока не установлена.

<a id="sym-887292"></a>

## vrpn_File_Connection::get_lowest_user_timestamp

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 140 · prototype

```
timeval vrpn_File_Connection::get_lowest_user_timestamp()
```

Комментарий исходника

```
returns the timestamp of the earliest in time user message
```

<a id="sym-887293"></a>

## vrpn_File_Connection::get_highest_user_timestamp

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 143 · prototype

```
timeval vrpn_File_Connection::get_highest_user_timestamp()
```

Комментарий исходника

```
returns the timestamp of the greatest-in-time user message
```

<a id="sym-887294"></a>

## vrpn_File_Connection::get_filename

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 146 · prototype

```
const char * vrpn_File_Connection::get_filename()
```

Комментарий исходника

```
returns the name of the file
```

<a id="sym-887295"></a>

## vrpn_File_Connection::jump_to_time

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 150 · prototype

```
int vrpn_File_Connection::jump_to_time(vrpn_float64 newtime)
```

Комментарий исходника

```
jump_to_time sets the current position to the given elapsed time
return 1 if we got to the specified time and 0 if we didn't
```

<a id="sym-887296"></a>

## vrpn_File_Connection::jump_to_time

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 151 · prototype

```
int vrpn_File_Connection::jump_to_time(timeval newtime)
```

Реализация для этой записи пока не установлена.

<a id="sym-887297"></a>

## vrpn_File_Connection::jump_to_filetime

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 155 · prototype

```
int vrpn_File_Connection::jump_to_filetime(timeval absolute_time)
```

Комментарий исходника

```
jump_to_filetime sets the current position to the given absolute time
return 1 if we got to the specified time and 0 if we didn't
```

<a id="sym-887298"></a>

## vrpn_File_Connection::limit_messages_played_back

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 163 · function

```
void vrpn_File_Connection::limit_messages_played_back(vrpn_uint32 max_playback)
```

Передаёт управление Jane_stop_this_crazy_thing с аргументами max_playback. Сам вызов записан как отдельная инструкция.

AST · строки 163–166

```
165 Вызывает Jane_stop_this_crazy_thing(max_playback)
```

<a id="sym-887299"></a>

## vrpn_File_Connection::find_superlative_user_times

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 190 · prototype

```
void vrpn_File_Connection::find_superlative_user_times()
```

Комментарий исходника

```
finds the timestamps of the earliest and highest-time user messages
```

<a id="sym-887300"></a>

## vrpn_File_Connection::vrpn_FileBookmark::vrpn_FileBookmark

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 201 · prototype

```
vrpn_File_Connection::vrpn_FileBookmark::vrpn_FileBookmark()
```

Вхождение вызова · строки 201–201

```
201 В теле другой функции вызывается vrpn_FileBookmark(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887301"></a>

## vrpn_File_Connection::vrpn_FileBookmark::~vrpn_FileBookmark

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 202 · prototype

```
vrpn_File_Connection::vrpn_FileBookmark::~vrpn_FileBookmark()
```

Реализация для этой записи пока не установлена.

<a id="sym-887302"></a>

## vrpn_File_Connection::store_stream_bookmark

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 211 · prototype

```
bool vrpn_File_Connection::store_stream_bookmark()
```

Реализация для этой записи пока не установлена.

<a id="sym-887303"></a>

## vrpn_File_Connection::return_to_bookmark

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 212 · prototype

```
bool vrpn_File_Connection::return_to_bookmark()
```

Реализация для этой записи пока не установлена.

<a id="sym-887304"></a>

## vrpn_File_Connection::FileTime_Accumulator::FileTime_Accumulator

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 232 · prototype

```
vrpn_File_Connection::FileTime_Accumulator::FileTime_Accumulator()
```

Вхождение вызова · строки 232–232

```
232 В теле другой функции вызывается FileTime_Accumulator(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887305"></a>

## vrpn_File_Connection::FileTime_Accumulator::accumulated

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 235 · function

```
const timeval & vrpn_File_Connection::FileTime_Accumulator::accumulated(void)
```

Границы Ctags · строки 235–238

```
237 Возвращает d_filetime_accum_since_last_playback
```

<a id="sym-887306"></a>

## vrpn_File_Connection::FileTime_Accumulator::time_of_last_accum

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 241 · function

```
const timeval & vrpn_File_Connection::FileTime_Accumulator::time_of_last_accum(void)
```

Границы Ctags · строки 241–241

```
241 Возвращает d_time_of_last_accum
```

<a id="sym-887307"></a>

## vrpn_File_Connection::FileTime_Accumulator::replay_rate

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 243 · function

```
vrpn_float32 vrpn_File_Connection::FileTime_Accumulator::replay_rate(void)
```

AST · строки 243–243

```
243 Возвращает d_replay_rate
```

<a id="sym-887308"></a>

## vrpn_File_Connection::FileTime_Accumulator::accumulate_to

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 248 · prototype

```
void vrpn_File_Connection::FileTime_Accumulator::accumulate_to(const timeval & now_time)
```

Комментарий исходника

```
add (d_replay_rate * (now_time - d_time_of_last_accum))
to d_filetime_accum_since_last_playback
then set d_time_of_last_accum to now_time
```

<a id="sym-887309"></a>

## vrpn_File_Connection::FileTime_Accumulator::set_replay_rate

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 252 · prototype

```
void vrpn_File_Connection::FileTime_Accumulator::set_replay_rate(vrpn_float32 new_rate)
```

Комментарий исходника

```
if current rate is non-zero, then time is accumulated
before d_replay_rate is set to new_rate
```

<a id="sym-887310"></a>

## vrpn_File_Connection::FileTime_Accumulator::reset_at_time

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 256 · prototype

```
void vrpn_File_Connection::FileTime_Accumulator::reset_at_time(const timeval & now_time)
```

Комментарий исходника

```
set d_time_of_last_accum to now_time
and set d_filetime_accum_since_last_playback to zero
```

<a id="sym-887311"></a>

## vrpn_File_Connection::play_to_user_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 266 · prototype

```
void vrpn_File_Connection::play_to_user_message()
```

Реализация для этой записи пока не установлена.

<a id="sym-887312"></a>

## vrpn_File_Connection::need_to_play

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 269 · prototype

```
int vrpn_File_Connection::need_to_play(timeval filetime)
```

Комментарий исходника

```
helper function for mainloop()
```

<a id="sym-887313"></a>

## vrpn_File_Connection::read_cookie

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 274 · prototype

```
int vrpn_File_Connection::read_cookie(void)
```

Комментарий исходника

```
checks the cookie at
the head of the log file;
exit on error!
```

<a id="sym-887314"></a>

## vrpn_File_Connection::read_entry

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 276 · prototype

```
int vrpn_File_Connection::read_entry(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887315"></a>

## vrpn_File_Connection::advance_currentLogEntry

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 282 · prototype

```
int vrpn_File_Connection::advance_currentLogEntry(void)
```

Комментарий исходника

```
Steps the currentLogEntry pointer forward one.
It handles both cases of preload and non-preload.
returns 0 on success, 1 on EOF, -1 on error
```

<a id="sym-887316"></a>

## vrpn_File_Connection::close_file

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 284 · prototype

```
int vrpn_File_Connection::close_file(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887317"></a>

## vrpn_File_Connection::handle_set_replay_rate

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 291 · prototype

```
int VRPN_CALLBACK vrpn_File_Connection::handle_set_replay_rate(void *,vrpn_HANDLERPARAM)
```

Реализация для этой записи пока не установлена.

<a id="sym-887318"></a>

## vrpn_File_Connection::handle_reset

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 292 · prototype

```
int VRPN_CALLBACK vrpn_File_Connection::handle_reset(void *,vrpn_HANDLERPARAM)
```

Реализация для этой записи пока не установлена.

<a id="sym-887319"></a>

## vrpn_File_Connection::handle_play_to_time

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileConnection.h, строка 293 · prototype

```
int VRPN_CALLBACK vrpn_File_Connection::handle_play_to_time(void *,vrpn_HANDLERPARAM)
```

Реализация для этой записи пока не установлена.

<a id="sym-887320"></a>

## vrpn_File_Controller::vrpn_File_Controller

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileController.h, строка 18 · prototype

```
vrpn_File_Controller::vrpn_File_Controller(vrpn_Connection *)
```

Вхождение вызова · строки 18–18

```
18 В теле другой функции вызывается vrpn_File_Controller(vrpn_Connection *). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887321"></a>

## vrpn_File_Controller::~vrpn_File_Controller

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileController.h, строка 19 · prototype

```
vrpn_File_Controller::~vrpn_File_Controller(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887322"></a>

## vrpn_File_Controller::set_replay_rate

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileController.h, строка 21 · prototype

```
void vrpn_File_Controller::set_replay_rate(vrpn_float32=1.0)
```

Реализация для этой записи пока не установлена.

<a id="sym-887323"></a>

## vrpn_File_Controller::reset

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileController.h, строка 24 · prototype

```
void vrpn_File_Controller::reset(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887324"></a>

## vrpn_File_Controller::play_to_time

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FileController.h, строка 29 · prototype

```
void vrpn_File_Controller::play_to_time(struct timeval t)
```

Реализация для этой записи пока не установлена.

<a id="sym-887325"></a>

## vrpn_ForceDevice::vrpn_ForceDevice

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 42 · prototype

```
vrpn_ForceDevice::vrpn_ForceDevice(const char * name,vrpn_Connection * c)
```

Вхождение вызова · строки 42–42

```
42 В теле другой функции вызывается vrpn_ForceDevice(const char *name, vrpn_Connection *c). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887326"></a>

## vrpn_ForceDevice::~vrpn_ForceDevice

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 43 · prototype

```
vrpn_ForceDevice::~vrpn_ForceDevice(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887327"></a>

## vrpn_ForceDevice::print_report

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 45 · prototype

```
void vrpn_ForceDevice::print_report(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887328"></a>

## vrpn_ForceDevice::print_plane

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 46 · prototype

```
void vrpn_ForceDevice::print_plane(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887329"></a>

## vrpn_ForceDevice::setSurfaceKspring

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 48 · function

```
void vrpn_ForceDevice::setSurfaceKspring(vrpn_float32 k)
```

Выполняет присваивание SurfaceKspring из k. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–48

```
48 Записывает в SurfaceKspring значение k
```

<a id="sym-887330"></a>

## vrpn_ForceDevice::setSurfaceKdamping

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 49 · function

```
void vrpn_ForceDevice::setSurfaceKdamping(vrpn_float32 d)
```

Выполняет присваивание SurfaceKdamping из d. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–49

```
49 Записывает в SurfaceKdamping значение d
```

<a id="sym-887331"></a>

## vrpn_ForceDevice::setSurfaceFstatic

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 50 · function

```
void vrpn_ForceDevice::setSurfaceFstatic(vrpn_float32 ks)
```

Выполняет присваивание SurfaceFstatic из ks. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–50

```
50 Записывает в SurfaceFstatic значение ks
```

<a id="sym-887332"></a>

## vrpn_ForceDevice::setSurfaceFdynamic

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 51 · function

```
void vrpn_ForceDevice::setSurfaceFdynamic(vrpn_float32 kd)
```

Выполняет присваивание SurfaceFdynamic из kd. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–51

```
51 Записывает в SurfaceFdynamic значение kd
```

<a id="sym-887333"></a>

## vrpn_ForceDevice::setRecoveryTime

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 52 · function

```
void vrpn_ForceDevice::setRecoveryTime(int rt)
```

Выполняет присваивание numRecCycles из rt. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–52

```
52 Записывает в numRecCycles значение rt
```

<a id="sym-887334"></a>

## vrpn_ForceDevice::setSurfaceKadhesionNormal

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 55 · function

```
void vrpn_ForceDevice::setSurfaceKadhesionNormal(vrpn_float32 k)
```

Выполняет присваивание SurfaceKadhesionNormal из k. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–58

```
57 Записывает в SurfaceKadhesionNormal значение k
```

<a id="sym-887335"></a>

## vrpn_ForceDevice::setSurfaceKadhesionLateral

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 59 · function

```
void vrpn_ForceDevice::setSurfaceKadhesionLateral(vrpn_float32 k)
```

Выполняет присваивание SurfaceKadhesionLateral из k. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–62

```
61 Записывает в SurfaceKadhesionLateral значение k
```

<a id="sym-887336"></a>

## vrpn_ForceDevice::setSurfaceBuzzFrequency

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 63 · function

```
void vrpn_ForceDevice::setSurfaceBuzzFrequency(vrpn_float32 freq)
```

Выполняет присваивание SurfaceBuzzFreq из freq. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–63

```
63 Записывает в SurfaceBuzzFreq значение freq
```

<a id="sym-887337"></a>

## vrpn_ForceDevice::setSurfaceBuzzAmplitude

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 64 · function

```
void vrpn_ForceDevice::setSurfaceBuzzAmplitude(vrpn_float32 amp)
```

Выполняет присваивание SurfaceBuzzAmp из amp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–64

```
64 Записывает в SurfaceBuzzAmp значение amp
```

<a id="sym-887338"></a>

## vrpn_ForceDevice::setSurfaceTextureWavelength

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 65 · function

```
void vrpn_ForceDevice::setSurfaceTextureWavelength(vrpn_float32 wl)
```

Выполняет присваивание SurfaceTextureWavelength из wl. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–68

```
67 Записывает в SurfaceTextureWavelength значение wl
```

<a id="sym-887339"></a>

## vrpn_ForceDevice::setSurfaceTextureAmplitude

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 69 · function

```
void vrpn_ForceDevice::setSurfaceTextureAmplitude(vrpn_float32 amp)
```

Выполняет присваивание SurfaceTextureAmplitude из amp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–72

```
71 Записывает в SurfaceTextureAmplitude значение amp
```

<a id="sym-887340"></a>

## vrpn_ForceDevice::setCustomEffect

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 74 · prototype

```
void vrpn_ForceDevice::setCustomEffect(vrpn_int32 effectId,vrpn_float32 * params=NULL,vrpn_uint32 nbParams=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-887341"></a>

## vrpn_ForceDevice::setFF_Origin

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 77 · function

```
void vrpn_ForceDevice::setFF_Origin(vrpn_float32 x,vrpn_float32 y,vrpn_float32 z)
```

AST · строки 77–82

```
79 Записывает в ff_origin[0] значение x
80 Записывает в ff_origin[1] значение y
81 Записывает в ff_origin[2] значение z
```

<a id="sym-887342"></a>

## vrpn_ForceDevice::setFF_Origin

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 83 · function

```
void vrpn_ForceDevice::setFF_Origin(vrpn_float32 x[3])
```

AST · строки 83–88

```
85 Записывает в ff_origin[0] значение x[0]
86 Записывает в ff_origin[1] значение x[1]
87 Записывает в ff_origin[2] значение x[2]
```

<a id="sym-887343"></a>

## vrpn_ForceDevice::setFF_Force

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 89 · function

```
void vrpn_ForceDevice::setFF_Force(vrpn_float32 fx,vrpn_float32 fy,vrpn_float32 fz)
```

AST · строки 89–94

```
91 Записывает в ff_force[0] значение fx
92 Записывает в ff_force[1] значение fy
93 Записывает в ff_force[2] значение fz
```

<a id="sym-887344"></a>

## vrpn_ForceDevice::setFF_Force

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 95 · function

```
void vrpn_ForceDevice::setFF_Force(vrpn_float32 f[3])
```

AST · строки 95–100

```
97 Записывает в ff_force[0] значение f[0]
98 Записывает в ff_force[1] значение f[1]
99 Записывает в ff_force[2] значение f[2]
```

<a id="sym-887345"></a>

## vrpn_ForceDevice::setFF_Jacobian

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 101 · function

```
void vrpn_ForceDevice::setFF_Jacobian(vrpn_float32 dfxdx,vrpn_float32 dfxdy,vrpn_float32 dfxdz,vrpn_float32 dfydx,vrpn_float32 dfydy,vrpn_float32 dfydz,vrpn_float32 dfzdx,vrpn_float32 dfzdy,vrpn_float32 dfzdz)
```

AST · строки 101–116

```
107 Записывает в ff_jacobian[0][0] значение dfxdx
108 Записывает в ff_jacobian[0][1] значение dfxdy
109 Записывает в ff_jacobian[0][2] значение dfxdz
110 Записывает в ff_jacobian[1][0] значение dfydx
111 Записывает в ff_jacobian[1][1] значение dfydy
112 Записывает в ff_jacobian[1][2] значение dfydz
113 Записывает в ff_jacobian[2][0] значение dfzdx
114 Записывает в ff_jacobian[2][1] значение dfzdy
115 Записывает в ff_jacobian[2][2] значение dfzdz
```

<a id="sym-887346"></a>

## vrpn_ForceDevice::setFF_Radius

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 117 · function

```
void vrpn_ForceDevice::setFF_Radius(vrpn_float32 r)
```

Выполняет присваивание ff_radius из r. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 117–117

```
117 Записывает в ff_radius значение r
```

<a id="sym-887347"></a>

## vrpn_ForceDevice::set_plane

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 119 · prototype

```
void vrpn_ForceDevice::set_plane(vrpn_float32 * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887348"></a>

## vrpn_ForceDevice::set_plane

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 120 · prototype

```
void vrpn_ForceDevice::set_plane(vrpn_float32 * p,vrpn_float32 d)
```

Реализация для этой записи пока не установлена.

<a id="sym-887349"></a>

## vrpn_ForceDevice::set_plane

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 121 · prototype

```
void vrpn_ForceDevice::set_plane(vrpn_float32 a,vrpn_float32 b,vrpn_float32 c,vrpn_float32 d)
```

Реализация для этой записи пока не установлена.

<a id="sym-887350"></a>

## vrpn_ForceDevice::sendError

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 124 · prototype

```
void vrpn_ForceDevice::sendError(int error_code)
```

Реализация для этой записи пока не установлена.

<a id="sym-887351"></a>

## vrpn_ForceDevice::getRecoveryTime

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 126 · function

```
int vrpn_ForceDevice::getRecoveryTime(void)
```

AST · строки 126–126

```
126 Возвращает numRecCycles
```

<a id="sym-887352"></a>

## vrpn_ForceDevice::connectionAvailable

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 127 · function

```
int vrpn_ForceDevice::connectionAvailable(void)
```

AST · строки 127–127

```
127 Возвращает (d_connection != NULL)
```

<a id="sym-887353"></a>

## vrpn_ForceDevice::register_types

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 139 · prototype

```
int vrpn_ForceDevice::register_types(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887354"></a>

## vrpn_ForceDevice::encode_custom_effect

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 195 · prototype

```
char * vrpn_ForceDevice::encode_custom_effect(vrpn_int32 & len,vrpn_uint32 effectId,const vrpn_float32 * params,vrpn_uint32 nbParams)
```

Комментарий исходника

```
ENCODING
ajout ONDIM
```

<a id="sym-887355"></a>

## vrpn_ForceDevice::encode_force

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 199 · prototype

```
char * vrpn_ForceDevice::encode_force(vrpn_int32 & length,const vrpn_float64 * force)
```

Комментарий исходника

```
fin ajout ONDIM
```

<a id="sym-887356"></a>

## vrpn_ForceDevice::encode_scp

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 200 · prototype

```
char * vrpn_ForceDevice::encode_scp(vrpn_int32 & length,const vrpn_float64 * pos,const vrpn_float64 * quat)
```

Реализация для этой записи пока не установлена.

<a id="sym-887357"></a>

## vrpn_ForceDevice::encode_plane

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 202 · prototype

```
char * vrpn_ForceDevice::encode_plane(vrpn_int32 & length,const vrpn_float32 * plane,const vrpn_float32 kspring,const vrpn_float32 kdamp,const vrpn_float32 fdyn,const vrpn_float32 fstat,const vrpn_int32 plane_index,const vrpn_int32 n_rec_cycles)
```

Реализация для этой записи пока не установлена.

<a id="sym-887358"></a>

## vrpn_ForceDevice::encode_surface_effects

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 208 · prototype

```
char * vrpn_ForceDevice::encode_surface_effects(vrpn_int32 & len,const vrpn_float32 k_adhesion_norm,const vrpn_float32 k_adhesion_lat,const vrpn_float32 tex_amp,const vrpn_float32 tex_wl,const vrpn_float32 buzz_amp,const vrpn_float32 buzz_freq)
```

Реализация для этой записи пока не установлена.

<a id="sym-887359"></a>

## vrpn_ForceDevice::encode_vertex

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 215 · prototype

```
char * vrpn_ForceDevice::encode_vertex(vrpn_int32 & len,const vrpn_int32 objNum,const vrpn_int32 vertNum,const vrpn_float32 x,const vrpn_float32 y,const vrpn_float32 z)
```

Реализация для этой записи пока не установлена.

<a id="sym-887360"></a>

## vrpn_ForceDevice::encode_normal

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 218 · prototype

```
char * vrpn_ForceDevice::encode_normal(vrpn_int32 & len,const vrpn_int32 objNum,const vrpn_int32 vertNum,const vrpn_float32 x,const vrpn_float32 y,const vrpn_float32 z)
```

Реализация для этой записи пока не установлена.

<a id="sym-887361"></a>

## vrpn_ForceDevice::encode_triangle

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 221 · prototype

```
char * vrpn_ForceDevice::encode_triangle(vrpn_int32 & len,const vrpn_int32 objNum,const vrpn_int32 triNum,const vrpn_int32 vert0,const vrpn_int32 vert1,const vrpn_int32 vert2,const vrpn_int32 norm0,const vrpn_int32 norm1,const vrpn_int32 norm2)
```

Реализация для этой записи пока не установлена.

<a id="sym-887362"></a>

## vrpn_ForceDevice::encode_removeTriangle

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 227 · prototype

```
char * vrpn_ForceDevice::encode_removeTriangle(vrpn_int32 & len,const vrpn_int32 objNum,const vrpn_int32 triNum)
```

Реализация для этой записи пока не установлена.

<a id="sym-887363"></a>

## vrpn_ForceDevice::encode_updateTrimeshChanges

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 229 · prototype

```
char * vrpn_ForceDevice::encode_updateTrimeshChanges(vrpn_int32 & len,const vrpn_int32 objNum,const vrpn_float32 kspring,const vrpn_float32 kdamp,const vrpn_float32 fdyn,const vrpn_float32 fstat)
```

Реализация для этой записи пока не установлена.

<a id="sym-887364"></a>

## vrpn_ForceDevice::encode_setTrimeshType

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 235 · prototype

```
char * vrpn_ForceDevice::encode_setTrimeshType(vrpn_int32 & len,const vrpn_int32 objNum,const vrpn_int32 type)
```

Реализация для этой записи пока не установлена.

<a id="sym-887365"></a>

## vrpn_ForceDevice::encode_trimeshTransform

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 237 · prototype

```
char * vrpn_ForceDevice::encode_trimeshTransform(vrpn_int32 & len,const vrpn_int32 objNum,const vrpn_float32 homMatrix[16])
```

Реализация для этой записи пока не установлена.

<a id="sym-887366"></a>

## vrpn_ForceDevice::encode_addObject

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 242 · prototype

```
char * vrpn_ForceDevice::encode_addObject(vrpn_int32 & len,const vrpn_int32 objNum,const vrpn_int32 ParentNum)
```

Комментарий исходника

```
*added encodes*//
```

<a id="sym-887367"></a>

## vrpn_ForceDevice::encode_addObjectExScene

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 244 · prototype

```
char * vrpn_ForceDevice::encode_addObjectExScene(vrpn_int32 & len,const vrpn_int32 objNum)
```

Реализация для этой записи пока не установлена.

<a id="sym-887368"></a>

## vrpn_ForceDevice::encode_objectPosition

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 246 · prototype

```
char * vrpn_ForceDevice::encode_objectPosition(vrpn_int32 & len,const vrpn_int32 objNum,const vrpn_float32 Pos[3])
```

Реализация для этой записи пока не установлена.

<a id="sym-887369"></a>

## vrpn_ForceDevice::encode_objectOrientation

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 248 · prototype

```
char * vrpn_ForceDevice::encode_objectOrientation(vrpn_int32 & len,const vrpn_int32 objNum,const vrpn_float32 axis[3],const vrpn_float32 angle)
```

Реализация для этой записи пока не установлена.

<a id="sym-887370"></a>

## vrpn_ForceDevice::encode_objectScale

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 252 · prototype

```
char * vrpn_ForceDevice::encode_objectScale(vrpn_int32 & len,const vrpn_int32 objNum,const vrpn_float32 Scale[3])
```

Реализация для этой записи пока не установлена.

<a id="sym-887371"></a>

## vrpn_ForceDevice::encode_removeObject

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 254 · prototype

```
char * vrpn_ForceDevice::encode_removeObject(vrpn_int32 & len,const vrpn_int32 objNum)
```

Реализация для этой записи пока не установлена.

<a id="sym-887372"></a>

## vrpn_ForceDevice::encode_clearTrimesh

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 255 · prototype

```
char * vrpn_ForceDevice::encode_clearTrimesh(vrpn_int32 & len,const vrpn_int32 objNum)
```

Реализация для этой записи пока не установлена.

<a id="sym-887373"></a>

## vrpn_ForceDevice::encode_moveToParent

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 256 · prototype

```
char * vrpn_ForceDevice::encode_moveToParent(vrpn_int32 & len,const vrpn_int32 objNum,const vrpn_int32 parentNum)
```

Реализация для этой записи пока не установлена.

<a id="sym-887374"></a>

## vrpn_ForceDevice::encode_setHapticOrigin

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 259 · prototype

```
char * vrpn_ForceDevice::encode_setHapticOrigin(vrpn_int32 & len,const vrpn_float32 Pos[3],const vrpn_float32 axis[3],const vrpn_float32 angle)
```

Реализация для этой записи пока не установлена.

<a id="sym-887375"></a>

## vrpn_ForceDevice::encode_setSceneOrigin

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 263 · prototype

```
char * vrpn_ForceDevice::encode_setSceneOrigin(vrpn_int32 & len,const vrpn_float32 Pos[3],const vrpn_float32 axis[3],const vrpn_float32 angle)
```

Реализация для этой записи пока не установлена.

<a id="sym-887376"></a>

## vrpn_ForceDevice::encode_setHapticScale

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 267 · prototype

```
char * vrpn_ForceDevice::encode_setHapticScale(vrpn_int32 & len,const vrpn_float32 Scale)
```

Реализация для этой записи пока не установлена.

<a id="sym-887377"></a>

## vrpn_ForceDevice::encode_setObjectIsTouchable

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 269 · prototype

```
char * vrpn_ForceDevice::encode_setObjectIsTouchable(vrpn_int32 & len,const vrpn_int32 objNum,const vrpn_bool isTouchable)
```

Реализация для этой записи пока не установлена.

<a id="sym-887378"></a>

## vrpn_ForceDevice::encode_forcefield

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 273 · prototype

```
char * vrpn_ForceDevice::encode_forcefield(vrpn_int32 & len,const vrpn_float32 origin[3],const vrpn_float32 force[3],const vrpn_float32 jacobian[3][3],const vrpn_float32 radius)
```

Реализация для этой записи пока не установлена.

<a id="sym-887379"></a>

## vrpn_ForceDevice::encode_error

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 278 · prototype

```
char * vrpn_ForceDevice::encode_error(vrpn_int32 & len,const vrpn_int32 error_code)
```

Реализация для этой записи пока не установлена.

<a id="sym-887380"></a>

## vrpn_ForceDevice::decode_custom_effect

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 282 · prototype

```
vrpn_int32 vrpn_ForceDevice::decode_custom_effect(const char * buffer,const vrpn_int32 len,vrpn_uint32 * effectId,vrpn_float32 ** params,vrpn_uint32 * nbParams)
```

Комментарий исходника

```
DECODING
ajout ONDIM
```

<a id="sym-887381"></a>

## vrpn_ForceDevice::decode_force

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 288 · prototype

```
vrpn_int32 vrpn_ForceDevice::decode_force(const char * buffer,const vrpn_int32 len,vrpn_float64 * force)
```

Комментарий исходника

```
fin ajout ONDIM
```

<a id="sym-887382"></a>

## vrpn_ForceDevice::decode_scp

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 290 · prototype

```
vrpn_int32 vrpn_ForceDevice::decode_scp(const char * buffer,const vrpn_int32 len,vrpn_float64 * pos,vrpn_float64 * quat)
```

Реализация для этой записи пока не установлена.

<a id="sym-887383"></a>

## vrpn_ForceDevice::decode_plane

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 292 · prototype

```
vrpn_int32 vrpn_ForceDevice::decode_plane(const char * buffer,const vrpn_int32 len,vrpn_float32 * plane,vrpn_float32 * kspring,vrpn_float32 * kdamp,vrpn_float32 * fdyn,vrpn_float32 * fstat,vrpn_int32 * plane_index,vrpn_int32 * n_rec_cycles)
```

Реализация для этой записи пока не установлена.

<a id="sym-887384"></a>

## vrpn_ForceDevice::decode_surface_effects

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 297 · prototype

```
vrpn_int32 vrpn_ForceDevice::decode_surface_effects(const char * buffer,const vrpn_int32 len,vrpn_float32 * k_adhesion_norm,vrpn_float32 * k_adhesion_lat,vrpn_float32 * tex_amp,vrpn_float32 * tex_wl,vrpn_float32 * buzz_amp,vrpn_float32 * buzz_freq)
```

Реализация для этой записи пока не установлена.

<a id="sym-887385"></a>

## vrpn_ForceDevice::decode_vertex

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 301 · prototype

```
vrpn_int32 vrpn_ForceDevice::decode_vertex(const char * buffer,const vrpn_int32 len,vrpn_int32 * objNum,vrpn_int32 * vertNum,vrpn_float32 * x,vrpn_float32 * y,vrpn_float32 * z)
```

Реализация для этой записи пока не установлена.

<a id="sym-887386"></a>

## vrpn_ForceDevice::decode_normal

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 305 · prototype

```
vrpn_int32 vrpn_ForceDevice::decode_normal(const char * buffer,const vrpn_int32 len,vrpn_int32 * objNum,vrpn_int32 * vertNum,vrpn_float32 * x,vrpn_float32 * y,vrpn_float32 * z)
```

Реализация для этой записи пока не установлена.

<a id="sym-887387"></a>

## vrpn_ForceDevice::decode_triangle

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 309 · prototype

```
vrpn_int32 vrpn_ForceDevice::decode_triangle(const char * buffer,const vrpn_int32 len,vrpn_int32 * objNum,vrpn_int32 * triNum,vrpn_int32 * vert0,vrpn_int32 * vert1,vrpn_int32 * vert2,vrpn_int32 * norm0,vrpn_int32 * norm1,vrpn_int32 * norm2)
```

Реализация для этой записи пока не установлена.

<a id="sym-887388"></a>

## vrpn_ForceDevice::decode_removeTriangle

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 314 · prototype

```
vrpn_int32 vrpn_ForceDevice::decode_removeTriangle(const char * buffer,const vrpn_int32 len,vrpn_int32 * objNum,vrpn_int32 * triNum)
```

Реализация для этой записи пока не установлена.

<a id="sym-887389"></a>

## vrpn_ForceDevice::decode_updateTrimeshChanges

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 319 · prototype

```
vrpn_int32 vrpn_ForceDevice::decode_updateTrimeshChanges(const char * buffer,const vrpn_int32 len,vrpn_int32 * objNum,vrpn_float32 * kspring,vrpn_float32 * kdamp,vrpn_float32 * fdyn,vrpn_float32 * fstat)
```

Реализация для этой записи пока не установлена.

<a id="sym-887390"></a>

## vrpn_ForceDevice::decode_setTrimeshType

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 323 · prototype

```
vrpn_int32 vrpn_ForceDevice::decode_setTrimeshType(const char * buffer,const vrpn_int32 len,vrpn_int32 * objNum,vrpn_int32 * type)
```

Реализация для этой записи пока не установлена.

<a id="sym-887391"></a>

## vrpn_ForceDevice::decode_trimeshTransform

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 327 · prototype

```
vrpn_int32 vrpn_ForceDevice::decode_trimeshTransform(const char * buffer,const vrpn_int32 len,vrpn_int32 * objNum,vrpn_float32 homMatrix[16])
```

Реализация для этой записи пока не установлена.

<a id="sym-887392"></a>

## vrpn_ForceDevice::decode_addObject

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 333 · prototype

```
vrpn_int32 vrpn_ForceDevice::decode_addObject(const char * buffer,vrpn_int32 len,vrpn_int32 * objNum,vrpn_int32 * ParentNum)
```

Комментарий исходника

```
*added decodes*//
```

<a id="sym-887393"></a>

## vrpn_ForceDevice::decode_addObjectExScene

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 336 · prototype

```
vrpn_int32 vrpn_ForceDevice::decode_addObjectExScene(const char * buffer,vrpn_int32 len,vrpn_int32 * objNum)
```

Реализация для этой записи пока не установлена.

<a id="sym-887394"></a>

## vrpn_ForceDevice::decode_objectPosition

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 339 · prototype

```
vrpn_int32 vrpn_ForceDevice::decode_objectPosition(const char * buffer,vrpn_int32 len,vrpn_int32 * objNum,vrpn_float32 Pos[3])
```

Реализация для этой записи пока не установлена.

<a id="sym-887395"></a>

## vrpn_ForceDevice::decode_objectOrientation

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 342 · prototype

```
vrpn_int32 vrpn_ForceDevice::decode_objectOrientation(const char * buffer,vrpn_int32 len,vrpn_int32 * objNum,vrpn_float32 axis[3],vrpn_float32 * angle)
```

Реализация для этой записи пока не установлена.

<a id="sym-887396"></a>

## vrpn_ForceDevice::decode_objectScale

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 347 · prototype

```
vrpn_int32 vrpn_ForceDevice::decode_objectScale(const char * buffer,vrpn_int32 len,vrpn_int32 * objNum,vrpn_float32 Scale[3])
```

Реализация для этой записи пока не установлена.

<a id="sym-887397"></a>

## vrpn_ForceDevice::decode_removeObject

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 350 · prototype

```
vrpn_int32 vrpn_ForceDevice::decode_removeObject(const char * buffer,vrpn_int32 len,vrpn_int32 * objNum)
```

Реализация для этой записи пока не установлена.

<a id="sym-887398"></a>

## vrpn_ForceDevice::decode_clearTrimesh

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 352 · prototype

```
vrpn_int32 vrpn_ForceDevice::decode_clearTrimesh(const char * buffer,vrpn_int32 len,vrpn_int32 * objNum)
```

Реализация для этой записи пока не установлена.

<a id="sym-887399"></a>

## vrpn_ForceDevice::decode_moveToParent

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 354 · prototype

```
vrpn_int32 vrpn_ForceDevice::decode_moveToParent(const char * buffer,vrpn_int32 len,vrpn_int32 * objNum,vrpn_int32 * parentNum)
```

Реализация для этой записи пока не установлена.

<a id="sym-887400"></a>

## vrpn_ForceDevice::decode_setHapticOrigin

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 358 · prototype

```
vrpn_int32 vrpn_ForceDevice::decode_setHapticOrigin(const char * buffer,vrpn_int32 len,vrpn_float32 Pos[3],vrpn_float32 axis[3],vrpn_float32 * angle)
```

Реализация для этой записи пока не установлена.

<a id="sym-887401"></a>

## vrpn_ForceDevice::decode_setHapticScale

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 362 · prototype

```
vrpn_int32 vrpn_ForceDevice::decode_setHapticScale(const char * buffer,vrpn_int32 len,vrpn_float32 * Scale)
```

Реализация для этой записи пока не установлена.

<a id="sym-887402"></a>

## vrpn_ForceDevice::decode_setSceneOrigin

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 364 · prototype

```
vrpn_int32 vrpn_ForceDevice::decode_setSceneOrigin(const char * buffer,vrpn_int32 len,vrpn_float32 Pos[3],vrpn_float32 axis[3],vrpn_float32 * angle)
```

Реализация для этой записи пока не установлена.

<a id="sym-887403"></a>

## vrpn_ForceDevice::decode_setObjectIsTouchable

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 368 · prototype

```
vrpn_int32 vrpn_ForceDevice::decode_setObjectIsTouchable(const char * buffer,vrpn_int32 len,vrpn_int32 * objNum,vrpn_bool * isTouchable)
```

Реализация для этой записи пока не установлена.

<a id="sym-887404"></a>

## vrpn_ForceDevice::decode_forcefield

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 374 · prototype

```
vrpn_int32 vrpn_ForceDevice::decode_forcefield(const char * buffer,const vrpn_int32 len,vrpn_float32 origin[3],vrpn_float32 force[3],vrpn_float32 jacobian[3][3],vrpn_float32 * radius)
```

Реализация для этой записи пока не установлена.

<a id="sym-887405"></a>

## vrpn_ForceDevice::decode_error

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 377 · prototype

```
vrpn_int32 vrpn_ForceDevice::decode_error(const char * buffer,const vrpn_int32 len,vrpn_int32 * error_code)
```

Реализация для этой записи пока не установлена.

<a id="sym-887406"></a>

## vrpn_ForceDevice::encode_enableConstraint

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 382 · prototype

```
char * vrpn_ForceDevice::encode_enableConstraint(vrpn_int32 & len,vrpn_int32 enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-887407"></a>

## vrpn_ForceDevice::decode_enableConstraint

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 383 · prototype

```
vrpn_int32 vrpn_ForceDevice::decode_enableConstraint(const char * buffer,const vrpn_int32 len,vrpn_int32 * enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-887408"></a>

## vrpn_ForceDevice::encode_setConstraintMode

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 387 · prototype

```
char * vrpn_ForceDevice::encode_setConstraintMode(vrpn_int32 & len,ConstraintGeometry mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-887409"></a>

## vrpn_ForceDevice::decode_setConstraintMode

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 389 · prototype

```
vrpn_int32 vrpn_ForceDevice::decode_setConstraintMode(const char * buffer,const vrpn_int32 len,ConstraintGeometry * mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-887410"></a>

## vrpn_ForceDevice::encode_setConstraintPoint

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 393 · prototype

```
char * vrpn_ForceDevice::encode_setConstraintPoint(vrpn_int32 & len,vrpn_float32 x,vrpn_float32 y,vrpn_float32 z)
```

Реализация для этой записи пока не установлена.

<a id="sym-887411"></a>

## vrpn_ForceDevice::decode_setConstraintPoint

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 395 · prototype

```
vrpn_int32 vrpn_ForceDevice::decode_setConstraintPoint(const char * buffer,const vrpn_int32 len,vrpn_float32 * x,vrpn_float32 * y,vrpn_float32 * z)
```

Реализация для этой записи пока не установлена.

<a id="sym-887412"></a>

## vrpn_ForceDevice::encode_setConstraintLinePoint

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 401 · prototype

```
char * vrpn_ForceDevice::encode_setConstraintLinePoint(vrpn_int32 & len,vrpn_float32 x,vrpn_float32 y,vrpn_float32 z)
```

Реализация для этой записи пока не установлена.

<a id="sym-887413"></a>

## vrpn_ForceDevice::decode_setConstraintLinePoint

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 403 · prototype

```
vrpn_int32 vrpn_ForceDevice::decode_setConstraintLinePoint(const char * buffer,const vrpn_int32 len,vrpn_float32 * x,vrpn_float32 * y,vrpn_float32 * z)
```

Реализация для этой записи пока не установлена.

<a id="sym-887414"></a>

## vrpn_ForceDevice::encode_setConstraintLineDirection

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 409 · prototype

```
char * vrpn_ForceDevice::encode_setConstraintLineDirection(vrpn_int32 & len,vrpn_float32 x,vrpn_float32 y,vrpn_float32 z)
```

Реализация для этой записи пока не установлена.

<a id="sym-887415"></a>

## vrpn_ForceDevice::decode_setConstraintLineDirection

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 413 · prototype

```
vrpn_int32 vrpn_ForceDevice::decode_setConstraintLineDirection(const char * buffer,const vrpn_int32 len,vrpn_float32 * x,vrpn_float32 * y,vrpn_float32 * z)
```

Реализация для этой записи пока не установлена.

<a id="sym-887416"></a>

## vrpn_ForceDevice::encode_setConstraintPlanePoint

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 419 · prototype

```
char * vrpn_ForceDevice::encode_setConstraintPlanePoint(vrpn_int32 & len,vrpn_float32 x,vrpn_float32 y,vrpn_float32 z)
```

Реализация для этой записи пока не установлена.

<a id="sym-887417"></a>

## vrpn_ForceDevice::decode_setConstraintPlanePoint

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 421 · prototype

```
vrpn_int32 vrpn_ForceDevice::decode_setConstraintPlanePoint(const char * buffer,const vrpn_int32 len,vrpn_float32 * x,vrpn_float32 * y,vrpn_float32 * z)
```

Реализация для этой записи пока не установлена.

<a id="sym-887418"></a>

## vrpn_ForceDevice::encode_setConstraintPlaneNormal

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 427 · prototype

```
char * vrpn_ForceDevice::encode_setConstraintPlaneNormal(vrpn_int32 & len,vrpn_float32 x,vrpn_float32 y,vrpn_float32 z)
```

Реализация для этой записи пока не установлена.

<a id="sym-887419"></a>

## vrpn_ForceDevice::decode_setConstraintPlaneNormal

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 430 · prototype

```
vrpn_int32 vrpn_ForceDevice::decode_setConstraintPlaneNormal(const char * buffer,const vrpn_int32 len,vrpn_float32 * x,vrpn_float32 * y,vrpn_float32 * z)
```

Реализация для этой записи пока не установлена.

<a id="sym-887420"></a>

## vrpn_ForceDevice::encode_setConstraintKSpring

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 436 · prototype

```
char * vrpn_ForceDevice::encode_setConstraintKSpring(vrpn_int32 & len,vrpn_float32 k)
```

Реализация для этой записи пока не установлена.

<a id="sym-887421"></a>

## vrpn_ForceDevice::decode_setConstraintKSpring

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 437 · prototype

```
vrpn_int32 vrpn_ForceDevice::decode_setConstraintKSpring(const char * buffer,const vrpn_int32 len,vrpn_float32 * k)
```

Реализация для этой записи пока не установлена.

<a id="sym-887422"></a>

## vrpn_ForceDevice::encodePoint

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 443 · prototype

```
char * vrpn_ForceDevice::encodePoint(vrpn_int32 & len,vrpn_float32 x,vrpn_float32 y,vrpn_float32 z)
```

Реализация для этой записи пока не установлена.

<a id="sym-887423"></a>

## vrpn_ForceDevice::decodePoint

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 445 · prototype

```
vrpn_int32 vrpn_ForceDevice::decodePoint(const char * buffer,const vrpn_int32 len,vrpn_float32 * x,vrpn_float32 * y,vrpn_float32 * z)
```

Реализация для этой записи пока не установлена.

<a id="sym-887424"></a>

## vrpn_ForceDevice_Remote::vrpn_ForceDevice_Remote

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 521 · prototype

```
vrpn_ForceDevice_Remote::vrpn_ForceDevice_Remote(const char * name,vrpn_Connection * cn=NULL)
```

Комментарий исходника

```
The name of the force device to connect to.
The connection argument is used only if you already have a connection
the device must listen on (it is not normally used).
```

<a id="sym-887425"></a>

## vrpn_ForceDevice_Remote::~vrpn_ForceDevice_Remote

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 522 · prototype

```
vrpn_ForceDevice_Remote::~vrpn_ForceDevice_Remote(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887426"></a>

## vrpn_ForceDevice_Remote::sendSurface

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 524 · prototype

```
void vrpn_ForceDevice_Remote::sendSurface(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887427"></a>

## vrpn_ForceDevice_Remote::startSurface

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 525 · prototype

```
void vrpn_ForceDevice_Remote::startSurface(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887428"></a>

## vrpn_ForceDevice_Remote::stopSurface

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 526 · prototype

```
void vrpn_ForceDevice_Remote::stopSurface(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887429"></a>

## vrpn_ForceDevice_Remote::setVertex

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 531 · prototype

```
void vrpn_ForceDevice_Remote::setVertex(vrpn_int32 vertNum,vrpn_float32 x,vrpn_float32 y,vrpn_float32 z)
```

Комментарий исходника

```
vertNum normNum and triNum start at 0
```

<a id="sym-887430"></a>

## vrpn_ForceDevice_Remote::setNormal

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 535 · prototype

```
void vrpn_ForceDevice_Remote::setNormal(vrpn_int32 normNum,vrpn_float32 x,vrpn_float32 y,vrpn_float32 z)
```

Комментарий исходника

```
NOTE: ghost doesn't take normals,
and normals still aren't implemented for Hcollide
```

<a id="sym-887431"></a>

## vrpn_ForceDevice_Remote::setTriangle

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 537 · prototype

```
void vrpn_ForceDevice_Remote::setTriangle(vrpn_int32 triNum,vrpn_int32 vert0,vrpn_int32 vert1,vrpn_int32 vert2,vrpn_int32 norm0=-1,vrpn_int32 norm1=-1,vrpn_int32 norm2=-1)
```

Реализация для этой записи пока не установлена.

<a id="sym-887432"></a>

## vrpn_ForceDevice_Remote::removeTriangle

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 540 · prototype

```
void vrpn_ForceDevice_Remote::removeTriangle(vrpn_int32 triNum)
```

Реализация для этой записи пока не установлена.

<a id="sym-887433"></a>

## vrpn_ForceDevice_Remote::updateTrimeshChanges

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 543 · prototype

```
void vrpn_ForceDevice_Remote::updateTrimeshChanges()
```

Комментарий исходника

```
should be called to incorporate the above changes into the
displayed trimesh
```

<a id="sym-887434"></a>

## vrpn_ForceDevice_Remote::setTrimeshTransform

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 545 · prototype

```
void vrpn_ForceDevice_Remote::setTrimeshTransform(vrpn_float32 homMatrix[16])
```

Комментарий исходника

```
set the trimesh's homogen transform matrix (in row major order)
```

<a id="sym-887435"></a>

## vrpn_ForceDevice_Remote::clearTrimesh

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 546 · prototype

```
void vrpn_ForceDevice_Remote::clearTrimesh(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887436"></a>

## vrpn_ForceDevice_Remote::addObject

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 552 · prototype

```
void vrpn_ForceDevice_Remote::addObject(vrpn_int32 objNum,vrpn_int32 ParentNum=-1)
```

Комментарий исходника

```
Add an object to the haptic scene as root (parent -1 = default) or as
child (ParentNum =the number of the parent)
```

<a id="sym-887437"></a>

## vrpn_ForceDevice_Remote::addObjectExScene

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 554 · prototype

```
void vrpn_ForceDevice_Remote::addObjectExScene(vrpn_int32 objNum)
```

Комментарий исходника

```
Add an object next to the haptic scene as root
```

<a id="sym-887438"></a>

## vrpn_ForceDevice_Remote::setObjectVertex

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 556 · prototype

```
void vrpn_ForceDevice_Remote::setObjectVertex(vrpn_int32 objNum,vrpn_int32 vertNum,vrpn_float32 x,vrpn_float32 y,vrpn_float32 z)
```

Комментарий исходника

```
vertNum normNum and triNum start at 0
```

<a id="sym-887439"></a>

## vrpn_ForceDevice_Remote::setObjectNormal

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 560 · prototype

```
void vrpn_ForceDevice_Remote::setObjectNormal(vrpn_int32 objNum,vrpn_int32 normNum,vrpn_float32 x,vrpn_float32 y,vrpn_float32 z)
```

Комментарий исходника

```
NOTE: ghost doesn't take normals,
and normals still aren't implemented for Hcollide
```

<a id="sym-887440"></a>

## vrpn_ForceDevice_Remote::setObjectTriangle

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 562 · prototype

```
void vrpn_ForceDevice_Remote::setObjectTriangle(vrpn_int32 objNum,vrpn_int32 triNum,vrpn_int32 vert0,vrpn_int32 vert1,vrpn_int32 vert2,vrpn_int32 norm0=-1,vrpn_int32 norm1=-1,vrpn_int32 norm2=-1)
```

Реализация для этой записи пока не установлена.

<a id="sym-887441"></a>

## vrpn_ForceDevice_Remote::removeObjectTriangle

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 566 · prototype

```
void vrpn_ForceDevice_Remote::removeObjectTriangle(vrpn_int32 objNum,vrpn_int32 triNum)
```

Реализация для этой записи пока не установлена.

<a id="sym-887442"></a>

## vrpn_ForceDevice_Remote::updateObjectTrimeshChanges

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 569 · prototype

```
void vrpn_ForceDevice_Remote::updateObjectTrimeshChanges(vrpn_int32 objNum)
```

Комментарий исходника

```
should be called to incorporate the above changes into the
displayed trimesh
```

<a id="sym-887443"></a>

## vrpn_ForceDevice_Remote::setObjectTrimeshTransform

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 571 · prototype

```
void vrpn_ForceDevice_Remote::setObjectTrimeshTransform(vrpn_int32 objNum,vrpn_float32 homMatrix[16])
```

Комментарий исходника

```
set the trimesh's homogen transform matrix (in row major order)
```

<a id="sym-887444"></a>

## vrpn_ForceDevice_Remote::setObjectPosition

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 574 · prototype

```
void vrpn_ForceDevice_Remote::setObjectPosition(vrpn_int32 objNum,vrpn_float32 Pos[3])
```

Комментарий исходника

```
set position of an object
```

<a id="sym-887445"></a>

## vrpn_ForceDevice_Remote::setObjectOrientation

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 576 · prototype

```
void vrpn_ForceDevice_Remote::setObjectOrientation(vrpn_int32 objNum,vrpn_float32 axis[3],vrpn_float32 angle)
```

Комментарий исходника

```
set orientation of an object
```

<a id="sym-887446"></a>

## vrpn_ForceDevice_Remote::setObjectScale

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 579 · prototype

```
void vrpn_ForceDevice_Remote::setObjectScale(vrpn_int32 objNum,vrpn_float32 Scale[3])
```

Комментарий исходника

```
set Scale of an object only x scale is supported at the moment
```

<a id="sym-887447"></a>

## vrpn_ForceDevice_Remote::removeObject

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 581 · prototype

```
void vrpn_ForceDevice_Remote::removeObject(vrpn_int32 objNum)
```

Комментарий исходника

```
remove an object from the scene
```

<a id="sym-887448"></a>

## vrpn_ForceDevice_Remote::clearObjectTrimesh

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 582 · prototype

```
void vrpn_ForceDevice_Remote::clearObjectTrimesh(vrpn_int32 objNum)
```

Реализация для этой записи пока не установлена.

<a id="sym-887449"></a>

## vrpn_ForceDevice_Remote::moveToParent

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 587 · prototype

```
void vrpn_ForceDevice_Remote::moveToParent(vrpn_int32 objNum,vrpn_int32 ParentNum)
```

Комментарий исходника

```
Change The parent of an object
```

<a id="sym-887450"></a>

## vrpn_ForceDevice_Remote::setHapticOrigin

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 589 · prototype

```
void vrpn_ForceDevice_Remote::setHapticOrigin(vrpn_float32 Pos[3],vrpn_float32 axis[3],vrpn_float32 angle)
```

Комментарий исходника

```
Set the Origin of the haptic device
```

<a id="sym-887451"></a>

## vrpn_ForceDevice_Remote::setHapticScale

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 592 · prototype

```
void vrpn_ForceDevice_Remote::setHapticScale(vrpn_float32 Scale)
```

Комментарий исходника

```
Set the scale factor of the haptic device
```

<a id="sym-887452"></a>

## vrpn_ForceDevice_Remote::setSceneOrigin

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 594 · prototype

```
void vrpn_ForceDevice_Remote::setSceneOrigin(vrpn_float32 Pos[3],vrpn_float32 axis[3],vrpn_float32 angle)
```

Комментарий исходника

```
Set the Origin of the scene
```

<a id="sym-887453"></a>

## vrpn_ForceDevice_Remote::getNewObjectID

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 598 · prototype

```
vrpn_int32 vrpn_ForceDevice_Remote::getNewObjectID()
```

Комментарий исходника

```
get new ID, use only if wish to use vrpn ids and do not want to manage
them yourself: ids need to be unique
```

<a id="sym-887454"></a>

## vrpn_ForceDevice_Remote::setObjectIsTouchable

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 600 · prototype

```
void vrpn_ForceDevice_Remote::setObjectIsTouchable(vrpn_int32 objNum,vrpn_bool IsTouchable=true)
```

Комментарий исходника

```
make an object touchable or not
```

<a id="sym-887455"></a>

## vrpn_ForceDevice_Remote::useHcollide

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 603 · prototype

```
void vrpn_ForceDevice_Remote::useHcollide()
```

Комментарий исходника

```
the next time we send a trimesh we will use the following type
```

<a id="sym-887456"></a>

## vrpn_ForceDevice_Remote::useGhost

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 604 · prototype

```
void vrpn_ForceDevice_Remote::useGhost()
```

Реализация для этой записи пока не установлена.

<a id="sym-887457"></a>

## vrpn_ForceDevice_Remote::enableConstraint

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 619 · prototype

```
void vrpn_ForceDevice_Remote::enableConstraint(vrpn_int32 enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-887458"></a>

## vrpn_ForceDevice_Remote::setConstraintMode

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 620 · prototype

```
void vrpn_ForceDevice_Remote::setConstraintMode(ConstraintGeometry mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-887459"></a>

## vrpn_ForceDevice_Remote::setConstraintPoint

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 621 · prototype

```
void vrpn_ForceDevice_Remote::setConstraintPoint(vrpn_float32 point[3])
```

Реализация для этой записи пока не установлена.

<a id="sym-887460"></a>

## vrpn_ForceDevice_Remote::setConstraintLinePoint

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 622 · prototype

```
void vrpn_ForceDevice_Remote::setConstraintLinePoint(vrpn_float32 point[3])
```

Реализация для этой записи пока не установлена.

<a id="sym-887461"></a>

## vrpn_ForceDevice_Remote::setConstraintLineDirection

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 623 · prototype

```
void vrpn_ForceDevice_Remote::setConstraintLineDirection(vrpn_float32 direction[3])
```

Реализация для этой записи пока не установлена.

<a id="sym-887462"></a>

## vrpn_ForceDevice_Remote::setConstraintPlanePoint

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 624 · prototype

```
void vrpn_ForceDevice_Remote::setConstraintPlanePoint(vrpn_float32 point[3])
```

Реализация для этой записи пока не установлена.

<a id="sym-887463"></a>

## vrpn_ForceDevice_Remote::setConstraintPlaneNormal

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 625 · prototype

```
void vrpn_ForceDevice_Remote::setConstraintPlaneNormal(vrpn_float32 normal[3])
```

Реализация для этой записи пока не установлена.

<a id="sym-887464"></a>

## vrpn_ForceDevice_Remote::setConstraintKSpring

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 626 · prototype

```
void vrpn_ForceDevice_Remote::setConstraintKSpring(vrpn_float32 k)
```

Реализация для этой записи пока не установлена.

<a id="sym-887465"></a>

## vrpn_ForceDevice_Remote::sendForceField

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 639 · prototype

```
void vrpn_ForceDevice_Remote::sendForceField(vrpn_float32 origin[3],vrpn_float32 force[3],vrpn_float32 jacobian[3][3],vrpn_float32 radius)
```

Реализация для этой записи пока не установлена.

<a id="sym-887466"></a>

## vrpn_ForceDevice_Remote::sendForceField

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 641 · prototype

```
void vrpn_ForceDevice_Remote::sendForceField(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887467"></a>

## vrpn_ForceDevice_Remote::stopForceField

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 642 · prototype

```
void vrpn_ForceDevice_Remote::stopForceField(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887468"></a>

## vrpn_ForceDevice_Remote::startEffect

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 645 · prototype

```
void vrpn_ForceDevice_Remote::startEffect(void)
```

Комментарий исходника

```
ajout ONDIM
```

<a id="sym-887469"></a>

## vrpn_ForceDevice_Remote::stopEffect

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 646 · prototype

```
void vrpn_ForceDevice_Remote::stopEffect(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887470"></a>

## vrpn_ForceDevice_Remote::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 650 · prototype

```
void vrpn_ForceDevice_Remote::mainloop()
```

Комментарий исходника

```
This routine calls the mainloop of the connection it is on
```

<a id="sym-887471"></a>

## vrpn_ForceDevice_Remote::register_force_change_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 654 · function

```
int vrpn_ForceDevice_Remote::register_force_change_handler(void * userdata,vrpn_FORCECHANGEHANDLER handler)
```

Возвращает результат d_change_list.register_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 654–658

```
657 Возвращает d_change_list.register_handler(userdata, handler)
```

<a id="sym-887472"></a>

## vrpn_ForceDevice_Remote::unregister_force_change_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 659 · function

```
int vrpn_ForceDevice_Remote::unregister_force_change_handler(void * userdata,vrpn_FORCECHANGEHANDLER handler)
```

Возвращает результат d_change_list.unregister_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 659–663

```
662 Возвращает d_change_list.unregister_handler(userdata, handler)
```

<a id="sym-887473"></a>

## vrpn_ForceDevice_Remote::register_scp_change_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 665 · function

```
int vrpn_ForceDevice_Remote::register_scp_change_handler(void * userdata,vrpn_FORCESCPHANDLER handler)
```

Возвращает результат d_scp_change_list.register_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 665–669

```
668 Возвращает d_scp_change_list.register_handler(userdata, handler)
```

<a id="sym-887474"></a>

## vrpn_ForceDevice_Remote::unregister_scp_change_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 670 · function

```
int vrpn_ForceDevice_Remote::unregister_scp_change_handler(void * userdata,vrpn_FORCESCPHANDLER handler)
```

Возвращает результат d_scp_change_list.unregister_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 670–674

```
673 Возвращает d_scp_change_list.unregister_handler(userdata, handler)
```

<a id="sym-887475"></a>

## vrpn_ForceDevice_Remote::register_error_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 676 · function

```
int vrpn_ForceDevice_Remote::register_error_handler(void * userdata,vrpn_FORCEERRORHANDLER handler)
```

Возвращает результат d_error_change_list.register_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 676–680

```
679 Возвращает d_error_change_list.register_handler(userdata, handler)
```

<a id="sym-887476"></a>

## vrpn_ForceDevice_Remote::unregister_error_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 681 · function

```
int vrpn_ForceDevice_Remote::unregister_error_handler(void * userdata,vrpn_FORCEERRORHANDLER handler)
```

Возвращает результат d_error_change_list.unregister_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 681–685

```
684 Возвращает d_error_change_list.unregister_handler(userdata, handler)
```

<a id="sym-887477"></a>

## vrpn_ForceDevice_Remote::handle_force_change_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 690 · prototype

```
int VRPN_CALLBACK vrpn_ForceDevice_Remote::handle_force_change_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887478"></a>

## vrpn_ForceDevice_Remote::handle_scp_change_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 694 · prototype

```
int VRPN_CALLBACK vrpn_ForceDevice_Remote::handle_scp_change_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887479"></a>

## vrpn_ForceDevice_Remote::handle_error_change_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 698 · prototype

```
int VRPN_CALLBACK vrpn_ForceDevice_Remote::handle_error_change_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887480"></a>

## vrpn_ForceDevice_Remote::send

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 716 · prototype

```
void vrpn_ForceDevice_Remote::send(const char * msgbuf,vrpn_int32 len,vrpn_int32 type)
```

Реализация для этой записи пока не установлена.

<a id="sym-887481"></a>

## vrpn_ForceDevice_Remote::constraintToForceField

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForceDevice.h, строка 723 · prototype

```
void vrpn_ForceDevice_Remote::constraintToForceField(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887482"></a>

## vrpn_ConnectionForwarder::vrpn_ConnectionForwarder

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Forwarder.h, строка 32 · prototype

```
vrpn_ConnectionForwarder::vrpn_ConnectionForwarder(vrpn_Connection * source,vrpn_Connection * destination)
```

Комментарий исходника

```
Set up to forward messages from <source> to <destination>
```

<a id="sym-887483"></a>

## vrpn_ConnectionForwarder::~vrpn_ConnectionForwarder

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Forwarder.h, строка 35 · prototype

```
vrpn_ConnectionForwarder::~vrpn_ConnectionForwarder(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887484"></a>

## vrpn_ConnectionForwarder::forward

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Forwarder.h, строка 42 · prototype

```
int vrpn_ConnectionForwarder::forward(const char * sourceName,const char * sourceServiceName,const char * destinationName,const char * destinationServiceName,vrpn_uint32 classOfService=vrpn_CONNECTION_RELIABLE)
```

Комментарий исходника

```
Begins forwarding of a message type.
Forwards messages of type <sourceName> and sender <sourceServiceName>,
sending them out as type <destinationName> from sender
<destinationServiceName>.
Return nonzero on failure.
```

<a id="sym-887485"></a>

## vrpn_ConnectionForwarder::unforward

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Forwarder.h, строка 48 · prototype

```
int vrpn_ConnectionForwarder::unforward(const char * sourceName,const char * sourceServiceName,const char * destinationName,const char * destinationServiceName,vrpn_uint32 classOfService=vrpn_CONNECTION_RELIABLE)
```

Комментарий исходника

```
Stops forwarding of a message type.
Return nonzero on failure.
```

<a id="sym-887486"></a>

## vrpn_ConnectionForwarder::handle_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Forwarder.h, строка 54 · prototype

```
int VRPN_CALLBACK vrpn_ConnectionForwarder::handle_message(void *,vrpn_HANDLERPARAM)
```

Реализация для этой записи пока не установлена.

<a id="sym-887487"></a>

## vrpn_ConnectionForwarder::map

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Forwarder.h, строка 59 · prototype

```
vrpn_int32 vrpn_ConnectionForwarder::map(vrpn_int32 * id,vrpn_int32 * serviceId,vrpn_uint32 * serviceClass)
```

Комментарий исходника

```
Translates (id, serviceId) from source to destination
and looks up intended class of service.
Returns nonzero if lookup fails.
```

<a id="sym-887488"></a>

## vrpn_ConnectionForwarder::vrpn_CONNECTIONFORWARDERRECORD::vrpn_CONNECTIONFORWARDERRECORD

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Forwarder.h, строка 67 · prototype

```
vrpn_ConnectionForwarder::vrpn_CONNECTIONFORWARDERRECORD::vrpn_CONNECTIONFORWARDERRECORD(vrpn_Connection *,vrpn_Connection *,const char *,const char *,const char *,const char *,vrpn_uint32)
```

Реализация для этой записи пока не установлена.

<a id="sym-887489"></a>

## vrpn_StreamForwarder::vrpn_StreamForwarder

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Forwarder.h, строка 88 · prototype

```
vrpn_StreamForwarder::vrpn_StreamForwarder(vrpn_Connection * source,const char * sourceServiceName,vrpn_Connection * destination,const char * destinationServiceName)
```

Комментарий исходника

```
Set up to forward messages from sender <sourceServiceName> on <source>
to <destination>, as if from sender <destinationServiceName>
```

<a id="sym-887490"></a>

## vrpn_StreamForwarder::~vrpn_StreamForwarder

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Forwarder.h, строка 92 · prototype

```
vrpn_StreamForwarder::~vrpn_StreamForwarder(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887491"></a>

## vrpn_StreamForwarder::forward

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Forwarder.h, строка 96 · prototype

```
int vrpn_StreamForwarder::forward(const char * sourceName,const char * destinationName,vrpn_uint32 classOfService=vrpn_CONNECTION_RELIABLE)
```

Комментарий исходника

```
Begins forwarding of a message type.
Return nonzero on failure.
```

<a id="sym-887492"></a>

## vrpn_StreamForwarder::unforward

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Forwarder.h, строка 101 · prototype

```
int vrpn_StreamForwarder::unforward(const char * sourceName,const char * destinationName,vrpn_uint32 classOfService=vrpn_CONNECTION_RELIABLE)
```

Комментарий исходника

```
Stops forwarding of a message type.
Return nonzero on failure.
```

<a id="sym-887493"></a>

## vrpn_StreamForwarder::handle_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Forwarder.h, строка 105 · prototype

```
int VRPN_CALLBACK vrpn_StreamForwarder::handle_message(void *,vrpn_HANDLERPARAM)
```

Реализация для этой записи пока не установлена.

<a id="sym-887494"></a>

## vrpn_StreamForwarder::map

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Forwarder.h, строка 110 · prototype

```
vrpn_int32 vrpn_StreamForwarder::map(vrpn_int32 * id,vrpn_uint32 * serviceClass)
```

Комментарий исходника

```
Translates (id, serviceId) from source to destination
and looks up intended class of service.
Returns nonzero if lookup fails.
```

<a id="sym-887495"></a>

## vrpn_StreamForwarder::vrpn_STREAMFORWARDERRECORD::vrpn_STREAMFORWARDERRECORD

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Forwarder.h, строка 119 · prototype

```
vrpn_StreamForwarder::vrpn_STREAMFORWARDERRECORD::vrpn_STREAMFORWARDERRECORD(vrpn_Connection *,vrpn_Connection *,const char *,const char *,vrpn_uint32)
```

Реализация для этой записи пока не установлена.

<a id="sym-887496"></a>

## vrpn_Forwarder_Brain::vrpn_Forwarder_Brain

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForwarderController.h, строка 41 · prototype

```
vrpn_Forwarder_Brain::vrpn_Forwarder_Brain(vrpn_Connection *)
```

Вхождение вызова · строки 41–41

```
41 В теле другой функции вызывается vrpn_Forwarder_Brain(vrpn_Connection *). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887497"></a>

## vrpn_Forwarder_Brain::~vrpn_Forwarder_Brain

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForwarderController.h, строка 42 · prototype

```
vrpn_Forwarder_Brain::~vrpn_Forwarder_Brain(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887498"></a>

## vrpn_Forwarder_Brain::start_remote_forwarding

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForwarderController.h, строка 46 · prototype

```
void vrpn_Forwarder_Brain::start_remote_forwarding(vrpn_int32 remote_port)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-887499"></a>

## vrpn_Forwarder_Brain::forward_message_type

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForwarderController.h, строка 51 · prototype

```
void vrpn_Forwarder_Brain::forward_message_type(vrpn_int32 remote_port,const char * service_name,const char * message_type)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-887500"></a>

## vrpn_Forwarder_Brain::encode_start_remote_forwarding

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForwarderController.h, строка 63 · prototype

```
char * vrpn_Forwarder_Brain::encode_start_remote_forwarding(vrpn_int32 * length,vrpn_int32 remote_port)
```

Реализация для этой записи пока не установлена.

<a id="sym-887501"></a>

## vrpn_Forwarder_Brain::encode_forward_message_type

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForwarderController.h, строка 65 · prototype

```
char * vrpn_Forwarder_Brain::encode_forward_message_type(vrpn_int32 * length,vrpn_int32 remote_port,const char * service_name,const char * message_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-887502"></a>

## vrpn_Forwarder_Brain::decode_start_remote_forwarding

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForwarderController.h, строка 70 · prototype

```
void vrpn_Forwarder_Brain::decode_start_remote_forwarding(const char * buffer,vrpn_int32 * remote_port)
```

Реализация для этой записи пока не установлена.

<a id="sym-887503"></a>

## vrpn_Forwarder_Brain::decode_forward_message_type

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForwarderController.h, строка 72 · prototype

```
void vrpn_Forwarder_Brain::decode_forward_message_type(const char * buffer,vrpn_int32 * remote_port,char ** service_name,char ** message_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-887504"></a>

## vrpn_Forwarder_Server::vrpn_Forwarder_Server

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForwarderController.h, строка 94 · prototype

```
vrpn_Forwarder_Server::vrpn_Forwarder_Server(vrpn_Connection *)
```

Вхождение вызова · строки 94–94

```
94 В теле другой функции вызывается vrpn_Forwarder_Server(vrpn_Connection *). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887505"></a>

## vrpn_Forwarder_Server::~vrpn_Forwarder_Server

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForwarderController.h, строка 95 · prototype

```
vrpn_Forwarder_Server::~vrpn_Forwarder_Server(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887506"></a>

## vrpn_Forwarder_Server::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForwarderController.h, строка 97 · prototype

```
void vrpn_Forwarder_Server::mainloop(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887507"></a>

## vrpn_Forwarder_Server::start_remote_forwarding

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForwarderController.h, строка 99 · prototype

```
void vrpn_Forwarder_Server::start_remote_forwarding(vrpn_int32 remote_port)
```

Реализация для этой записи пока не установлена.

<a id="sym-887508"></a>

## vrpn_Forwarder_Server::forward_message_type

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForwarderController.h, строка 101 · prototype

```
void vrpn_Forwarder_Server::forward_message_type(vrpn_int32 remote_port,const char * service_name,const char * message_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-887509"></a>

## vrpn_Forwarder_Server::handle_start

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForwarderController.h, строка 109 · prototype

```
int VRPN_CALLBACK vrpn_Forwarder_Server::handle_start(void *,vrpn_HANDLERPARAM)
```

Реализация для этой записи пока не установлена.

<a id="sym-887510"></a>

## vrpn_Forwarder_Server::handle_forward

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForwarderController.h, строка 110 · prototype

```
int VRPN_CALLBACK vrpn_Forwarder_Server::handle_forward(void *,vrpn_HANDLERPARAM)
```

Реализация для этой записи пока не установлена.

<a id="sym-887511"></a>

## vrpn_Forwarder_Controller::vrpn_Forwarder_Controller

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForwarderController.h, строка 121 · prototype

```
vrpn_Forwarder_Controller::vrpn_Forwarder_Controller(vrpn_Connection *)
```

Вхождение вызова · строки 121–121

```
121 В теле другой функции вызывается vrpn_Forwarder_Controller(vrpn_Connection *). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887512"></a>

## vrpn_Forwarder_Controller::~vrpn_Forwarder_Controller

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForwarderController.h, строка 122 · prototype

```
vrpn_Forwarder_Controller::~vrpn_Forwarder_Controller(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887513"></a>

## vrpn_Forwarder_Controller::start_remote_forwarding

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForwarderController.h, строка 124 · prototype

```
void vrpn_Forwarder_Controller::start_remote_forwarding(vrpn_int32 remote_port)
```

Реализация для этой записи пока не установлена.

<a id="sym-887514"></a>

## vrpn_Forwarder_Controller::forward_message_type

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_ForwarderController.h, строка 126 · prototype

```
void vrpn_Forwarder_Controller::forward_message_type(vrpn_int32 remote_port,const char * service_name,const char * message_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-887515"></a>

## vrpn_FunctionGenerator_function::~vrpn_FunctionGenerator_function

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 37 · prototype

```
vrpn_FunctionGenerator_function::~vrpn_FunctionGenerator_function()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-887516"></a>

## vrpn_FunctionGenerator_function::generateValues

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 45 · prototype

```
vrpn_float32 vrpn_FunctionGenerator_function::generateValues(vrpn_float32 * buf,vrpn_uint32 nValues,vrpn_float32 startTime,vrpn_float32 sampleRate,vrpn_FunctionGenerator_channel * channel) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-887517"></a>

## vrpn_FunctionGenerator_function::encode_to

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 55 · prototype

```
vrpn_int32 vrpn_FunctionGenerator_function::encode_to(char ** buf,vrpn_int32 & len) const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-887518"></a>

## vrpn_FunctionGenerator_function::decode_from

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 63 · prototype

```
vrpn_int32 vrpn_FunctionGenerator_function::decode_from(const char ** buf,vrpn_int32 & len)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-887519"></a>

## vrpn_FunctionGenerator_function::clone

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 65 · prototype

```
vrpn_FunctionGenerator_function * vrpn_FunctionGenerator_function::clone() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-887520"></a>

## vrpn_FunctionGenerator_function::getFunctionCode

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 76 · prototype

```
FunctionCode vrpn_FunctionGenerator_function::getFunctionCode() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-887521"></a>

## vrpn_FunctionGenerator_function_NULL::vrpn_FunctionGenerator_function_NULL

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 87 · function

```
vrpn_FunctionGenerator_function_NULL::vrpn_FunctionGenerator_function_NULL()
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-887522"></a>

## vrpn_FunctionGenerator_function_NULL::~vrpn_FunctionGenerator_function_NULL

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 88 · function

```
vrpn_FunctionGenerator_function_NULL::~vrpn_FunctionGenerator_function_NULL()
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-887523"></a>

## vrpn_FunctionGenerator_function_NULL::generateValues

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 90 · prototype

```
vrpn_float32 vrpn_FunctionGenerator_function_NULL::generateValues(vrpn_float32 * buf,vrpn_uint32 nValues,vrpn_float32 startTime,vrpn_float32 sampleRate,vrpn_FunctionGenerator_channel * channel) const
```

Реализация для этой записи пока не установлена.

<a id="sym-887524"></a>

## vrpn_FunctionGenerator_function_NULL::encode_to

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 94 · prototype

```
vrpn_int32 vrpn_FunctionGenerator_function_NULL::encode_to(char ** buf,vrpn_int32 & len) const
```

Реализация для этой записи пока не установлена.

<a id="sym-887525"></a>

## vrpn_FunctionGenerator_function_NULL::decode_from

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 95 · prototype

```
vrpn_int32 vrpn_FunctionGenerator_function_NULL::decode_from(const char ** buf,vrpn_int32 & len)
```

Реализация для этой записи пока не установлена.

<a id="sym-887526"></a>

## vrpn_FunctionGenerator_function_NULL::clone

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 96 · prototype

```
vrpn_FunctionGenerator_function * vrpn_FunctionGenerator_function_NULL::clone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-887527"></a>

## vrpn_FunctionGenerator_function_NULL::getFunctionCode

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 98 · function

```
FunctionCode vrpn_FunctionGenerator_function_NULL::getFunctionCode() const
```

AST · строки 98–98

```
98 Возвращает FUNCTION_NULL
```

<a id="sym-887528"></a>

## vrpn_FunctionGenerator_function_script::vrpn_FunctionGenerator_function_script

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 107 · prototype

```
vrpn_FunctionGenerator_function_script::vrpn_FunctionGenerator_function_script()
```

Вхождение вызова · строки 107–107

```
107 В теле другой функции вызывается vrpn_FunctionGenerator_function_script( ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887529"></a>

## vrpn_FunctionGenerator_function_script::vrpn_FunctionGenerator_function_script

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 108 · prototype

```
vrpn_FunctionGenerator_function_script::vrpn_FunctionGenerator_function_script(const char * script)
```

Реализация для этой записи пока не установлена.

<a id="sym-887530"></a>

## vrpn_FunctionGenerator_function_script::vrpn_FunctionGenerator_function_script

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 109 · prototype

```
vrpn_FunctionGenerator_function_script::vrpn_FunctionGenerator_function_script(const vrpn_FunctionGenerator_function_script &)
```

Реализация для этой записи пока не установлена.

<a id="sym-887531"></a>

## vrpn_FunctionGenerator_function_script::~vrpn_FunctionGenerator_function_script

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 110 · prototype

```
vrpn_FunctionGenerator_function_script::~vrpn_FunctionGenerator_function_script()
```

Реализация для этой записи пока не установлена.

<a id="sym-887532"></a>

## vrpn_FunctionGenerator_function_script::generateValues

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 112 · prototype

```
vrpn_float32 vrpn_FunctionGenerator_function_script::generateValues(vrpn_float32 * buf,vrpn_uint32 nValues,vrpn_float32 startTime,vrpn_float32 sampleRate,vrpn_FunctionGenerator_channel * channel) const
```

Реализация для этой записи пока не установлена.

<a id="sym-887533"></a>

## vrpn_FunctionGenerator_function_script::encode_to

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 116 · prototype

```
vrpn_int32 vrpn_FunctionGenerator_function_script::encode_to(char ** buf,vrpn_int32 & len) const
```

Реализация для этой записи пока не установлена.

<a id="sym-887534"></a>

## vrpn_FunctionGenerator_function_script::decode_from

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 117 · prototype

```
vrpn_int32 vrpn_FunctionGenerator_function_script::decode_from(const char ** buf,vrpn_int32 & len)
```

Реализация для этой записи пока не установлена.

<a id="sym-887535"></a>

## vrpn_FunctionGenerator_function_script::clone

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 118 · prototype

```
vrpn_FunctionGenerator_function * vrpn_FunctionGenerator_function_script::clone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-887536"></a>

## vrpn_FunctionGenerator_function_script::getScript

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 122 · prototype

```
char * vrpn_FunctionGenerator_function_script::getScript() const
```

Комментарий исходника

```
returns a copy of the script.  caller is responsible for
calling 'delete []' to free the returned string.
```

<a id="sym-887537"></a>

## vrpn_FunctionGenerator_function_script::getConstScript

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 124 · function

```
const char * vrpn_FunctionGenerator_function_script::getConstScript() const
```

AST · строки 124–125

```
125 Возвращает script
```

<a id="sym-887538"></a>

## vrpn_FunctionGenerator_function_script::setScript

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 127 · prototype

```
vrpn_bool vrpn_FunctionGenerator_function_script::setScript(char * script)
```

Реализация для этой записи пока не установлена.

<a id="sym-887539"></a>

## vrpn_FunctionGenerator_function_script::getFunctionCode

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 130 · function

```
FunctionCode vrpn_FunctionGenerator_function_script::getFunctionCode() const
```

AST · строки 130–130

```
130 Возвращает FUNCTION_SCRIPT
```

<a id="sym-887540"></a>

## vrpn_FunctionGenerator_channel::vrpn_FunctionGenerator_channel

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 141 · prototype

```
vrpn_FunctionGenerator_channel::vrpn_FunctionGenerator_channel()
```

Вхождение вызова · строки 141–141

```
141 В теле другой функции вызывается vrpn_FunctionGenerator_channel( ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887541"></a>

## vrpn_FunctionGenerator_channel::vrpn_FunctionGenerator_channel

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 142 · prototype

```
vrpn_FunctionGenerator_channel::vrpn_FunctionGenerator_channel(vrpn_FunctionGenerator_function * function)
```

Вхождение вызова · строки 142–142

```
142 В теле другой функции вызывается vrpn_FunctionGenerator_channel( vrpn_FunctionGenerator_function* function ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887542"></a>

## vrpn_FunctionGenerator_channel::~vrpn_FunctionGenerator_channel

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 143 · prototype

```
vrpn_FunctionGenerator_channel::~vrpn_FunctionGenerator_channel()
```

Реализация для этой записи пока не установлена.

<a id="sym-887543"></a>

## vrpn_FunctionGenerator_channel::getFunction

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 145 · function

```
const vrpn_FunctionGenerator_function * vrpn_FunctionGenerator_channel::getFunction() const
```

AST · строки 145–145

```
145 Возвращает function
```

<a id="sym-887544"></a>

## vrpn_FunctionGenerator_channel::setFunction

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 146 · prototype

```
void vrpn_FunctionGenerator_channel::setFunction(vrpn_FunctionGenerator_function * function)
```

Реализация для этой записи пока не установлена.

<a id="sym-887545"></a>

## vrpn_FunctionGenerator_channel::encode_to

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 149 · prototype

```
vrpn_int32 vrpn_FunctionGenerator_channel::encode_to(char ** buf,vrpn_int32 & len) const
```

Комментарий исходника

```
these return zero on success and negative on some failure.
```

<a id="sym-887546"></a>

## vrpn_FunctionGenerator_channel::decode_from

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 150 · prototype

```
vrpn_int32 vrpn_FunctionGenerator_channel::decode_from(const char ** buf,vrpn_int32 & len)
```

Реализация для этой записи пока не установлена.

<a id="sym-887547"></a>

## vrpn_FunctionGenerator::vrpn_FunctionGenerator

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 161 · prototype

```
vrpn_FunctionGenerator::vrpn_FunctionGenerator(const char * name,vrpn_Connection * c=NULL)
```

Вхождение вызова · строки 161–161

```
161 В теле другой функции вызывается vrpn_FunctionGenerator( const char* name, vrpn_Connection* c = NULL ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887548"></a>

## vrpn_FunctionGenerator::~vrpn_FunctionGenerator

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 162 · prototype

```
vrpn_FunctionGenerator::~vrpn_FunctionGenerator()
```

Реализация для этой записи пока не установлена.

<a id="sym-887549"></a>

## vrpn_FunctionGenerator::getChannel

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 166 · prototype

```
const vrpn_FunctionGenerator_channel * vrpn_FunctionGenerator::getChannel(vrpn_uint32 channelNum)
```

Комментарий исходника

```
returns the requested channel, or null if channelNum is
greater than the maximum number of channels.
```

<a id="sym-887550"></a>

## vrpn_FunctionGenerator::getNumChannels

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 168 · function

```
vrpn_uint32 vrpn_FunctionGenerator::getNumChannels() const
```

AST · строки 168–168

```
168 Возвращает numChannels
```

<a id="sym-887551"></a>

## vrpn_FunctionGenerator::getSampleRate

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 170 · function

```
vrpn_float32 vrpn_FunctionGenerator::getSampleRate()
```

AST · строки 170–171

```
171 Возвращает sampleRate
```

<a id="sym-887552"></a>

## vrpn_FunctionGenerator::register_types

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 204 · prototype

```
int vrpn_FunctionGenerator::register_types()
```

Реализация для этой записи пока не установлена.

<a id="sym-887553"></a>

## vrpn_FunctionGenerator_Server::vrpn_FunctionGenerator_Server

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 214 · prototype

```
vrpn_FunctionGenerator_Server::vrpn_FunctionGenerator_Server(const char * name,vrpn_uint32 numChannels=vrpn_FUNCTION_CHANNELS_MAX,vrpn_Connection * c=NULL)
```

Вхождение вызова · строки 214–214

```
214 В теле другой функции вызывается vrpn_FunctionGenerator_Server( const char* name, vrpn_uint32 numChannels = vrpn_FUNCTION_CHANNELS_MAX, vrpn_Connection* c = NULL ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887554"></a>

## vrpn_FunctionGenerator_Server::~vrpn_FunctionGenerator_Server

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 215 · prototype

```
vrpn_FunctionGenerator_Server::~vrpn_FunctionGenerator_Server()
```

Реализация для этой записи пока не установлена.

<a id="sym-887555"></a>

## vrpn_FunctionGenerator_Server::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 217 · prototype

```
void vrpn_FunctionGenerator_Server::mainloop()
```

Реализация для этой записи пока не установлена.

<a id="sym-887556"></a>

## vrpn_FunctionGenerator_Server::setChannel

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 223 · prototype

```
void vrpn_FunctionGenerator_Server::setChannel(vrpn_uint32 channelNum,vrpn_FunctionGenerator_channel * channel)
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-887557"></a>

## vrpn_FunctionGenerator_Server::start

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 224 · prototype

```
void vrpn_FunctionGenerator_Server::start()
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-887558"></a>

## vrpn_FunctionGenerator_Server::stop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 225 · prototype

```
void vrpn_FunctionGenerator_Server::stop()
```

Явное объявление · строки 225–225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-887559"></a>

## vrpn_FunctionGenerator_Server::setSampleRate

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 226 · prototype

```
void vrpn_FunctionGenerator_Server::setSampleRate(vrpn_float32 rate)
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-887560"></a>

## vrpn_FunctionGenerator_Server::setNumChannels

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 228 · prototype

```
vrpn_uint32 vrpn_FunctionGenerator_Server::setNumChannels(vrpn_uint32 numChannels)
```

Реализация для этой записи пока не установлена.

<a id="sym-887561"></a>

## vrpn_FunctionGenerator_Server::getInterpreterDescription

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 232 · prototype

```
const char * vrpn_FunctionGenerator_Server::getInterpreterDescription()
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-887562"></a>

## vrpn_FunctionGenerator_Server::handle_channel_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 236 · prototype

```
int VRPN_CALLBACK vrpn_FunctionGenerator_Server::handle_channel_message(void * userdata,vrpn_HANDLERPARAM p)
```

Комментарий исходника

```
sub-classes should not override these methods; these take care of
receiving requests
```

<a id="sym-887563"></a>

## vrpn_FunctionGenerator_Server::handle_channelRequest_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 237 · prototype

```
int VRPN_CALLBACK vrpn_FunctionGenerator_Server::handle_channelRequest_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887564"></a>

## vrpn_FunctionGenerator_Server::handle_allChannelRequest_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 238 · prototype

```
int VRPN_CALLBACK vrpn_FunctionGenerator_Server::handle_allChannelRequest_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887565"></a>

## vrpn_FunctionGenerator_Server::handle_start_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 239 · prototype

```
int VRPN_CALLBACK vrpn_FunctionGenerator_Server::handle_start_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887566"></a>

## vrpn_FunctionGenerator_Server::handle_stop_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 240 · prototype

```
int VRPN_CALLBACK vrpn_FunctionGenerator_Server::handle_stop_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887567"></a>

## vrpn_FunctionGenerator_Server::handle_sample_rate_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 241 · prototype

```
int VRPN_CALLBACK vrpn_FunctionGenerator_Server::handle_sample_rate_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887568"></a>

## vrpn_FunctionGenerator_Server::handle_interpreter_request_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 242 · prototype

```
int VRPN_CALLBACK vrpn_FunctionGenerator_Server::handle_interpreter_request_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887569"></a>

## vrpn_FunctionGenerator_Server::sendChannelReply

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 249 · prototype

```
int vrpn_FunctionGenerator_Server::sendChannelReply(vrpn_uint32 channelNum)
```

Комментарий исходника

```
sub-classes should call these functions to inform the remote side of
changes (or of non-changes, when a requested change cannot be accepted).
returns 0 on success and negative on failure.
```

<a id="sym-887570"></a>

## vrpn_FunctionGenerator_Server::sendSampleRateReply

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 250 · prototype

```
int vrpn_FunctionGenerator_Server::sendSampleRateReply()
```

Реализация для этой записи пока не установлена.

<a id="sym-887571"></a>

## vrpn_FunctionGenerator_Server::sendStartReply

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 251 · prototype

```
int vrpn_FunctionGenerator_Server::sendStartReply(vrpn_bool started)
```

Реализация для этой записи пока не установлена.

<a id="sym-887572"></a>

## vrpn_FunctionGenerator_Server::sendStopReply

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 252 · prototype

```
int vrpn_FunctionGenerator_Server::sendStopReply(vrpn_bool stopped)
```

Реализация для этой записи пока не установлена.

<a id="sym-887573"></a>

## vrpn_FunctionGenerator_Server::sendInterpreterDescription

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 253 · prototype

```
int vrpn_FunctionGenerator_Server::sendInterpreterDescription()
```

Реализация для этой записи пока не установлена.

<a id="sym-887574"></a>

## vrpn_FunctionGenerator_Server::sendError

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 256 · prototype

```
int vrpn_FunctionGenerator_Server::sendError(FGError error,vrpn_int32 channel)
```

Комментарий исходника

```
sub-classes should use this function to report an error in function generation
```

<a id="sym-887575"></a>

## vrpn_FunctionGenerator_Server::decode_channel

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 258 · prototype

```
vrpn_int32 vrpn_FunctionGenerator_Server::decode_channel(const char * buf,const vrpn_int32 len,vrpn_uint32 & channelNum,vrpn_FunctionGenerator_channel & channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-887576"></a>

## vrpn_FunctionGenerator_Server::decode_channel_request

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 260 · prototype

```
vrpn_int32 vrpn_FunctionGenerator_Server::decode_channel_request(const char * buf,const vrpn_int32 len,vrpn_uint32 & channelNum)
```

Реализация для этой записи пока не установлена.

<a id="sym-887577"></a>

## vrpn_FunctionGenerator_Server::decode_sampleRate_request

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 261 · prototype

```
vrpn_int32 vrpn_FunctionGenerator_Server::decode_sampleRate_request(const char * buf,const vrpn_int32 len,vrpn_float32 & sampleRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-887578"></a>

## vrpn_FunctionGenerator_Server::encode_channel_reply

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 263 · prototype

```
vrpn_int32 vrpn_FunctionGenerator_Server::encode_channel_reply(char ** buf,vrpn_int32 & len,const vrpn_uint32 channelNum)
```

Реализация для этой записи пока не установлена.

<a id="sym-887579"></a>

## vrpn_FunctionGenerator_Server::encode_start_reply

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 264 · prototype

```
vrpn_int32 vrpn_FunctionGenerator_Server::encode_start_reply(char ** buf,vrpn_int32 & len,const vrpn_bool isStarted)
```

Реализация для этой записи пока не установлена.

<a id="sym-887580"></a>

## vrpn_FunctionGenerator_Server::encode_stop_reply

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 265 · prototype

```
vrpn_int32 vrpn_FunctionGenerator_Server::encode_stop_reply(char ** buf,vrpn_int32 & len,const vrpn_bool isStopped)
```

Реализация для этой записи пока не установлена.

<a id="sym-887581"></a>

## vrpn_FunctionGenerator_Server::encode_sampleRate_reply

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 266 · prototype

```
vrpn_int32 vrpn_FunctionGenerator_Server::encode_sampleRate_reply(char ** buf,vrpn_int32 & len,const vrpn_float32 sampleRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-887582"></a>

## vrpn_FunctionGenerator_Server::encode_interpreterDescription_reply

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 267 · prototype

```
vrpn_int32 vrpn_FunctionGenerator_Server::encode_interpreterDescription_reply(char ** buf,vrpn_int32 & len,const char * desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-887583"></a>

## vrpn_FunctionGenerator_Server::encode_error_report

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 268 · prototype

```
vrpn_int32 vrpn_FunctionGenerator_Server::encode_error_report(char ** buf,vrpn_int32 & len,const FGError err,const vrpn_int32 channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-887584"></a>

## vrpn_FunctionGenerator_Remote::vrpn_FunctionGenerator_Remote

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 350 · prototype

```
vrpn_FunctionGenerator_Remote::vrpn_FunctionGenerator_Remote(const char * name,vrpn_Connection * c=NULL)
```

Вхождение вызова · строки 350–350

```
350 В теле другой функции вызывается vrpn_FunctionGenerator_Remote( const char* name, vrpn_Connection* c = NULL ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887585"></a>

## vrpn_FunctionGenerator_Remote::~vrpn_FunctionGenerator_Remote

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 351 · function

```
vrpn_FunctionGenerator_Remote::~vrpn_FunctionGenerator_Remote()
```

AST · строки 351–351

```
351 Пустое тело функции.
```

<a id="sym-887586"></a>

## vrpn_FunctionGenerator_Remote::setChannel

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 353 · prototype

```
int vrpn_FunctionGenerator_Remote::setChannel(const vrpn_uint32 channelNum,const vrpn_FunctionGenerator_channel * channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-887587"></a>

## vrpn_FunctionGenerator_Remote::requestChannel

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 354 · prototype

```
int vrpn_FunctionGenerator_Remote::requestChannel(const vrpn_uint32 channelNum)
```

Реализация для этой записи пока не установлена.

<a id="sym-887588"></a>

## vrpn_FunctionGenerator_Remote::requestAllChannels

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 355 · prototype

```
int vrpn_FunctionGenerator_Remote::requestAllChannels()
```

Реализация для этой записи пока не установлена.

<a id="sym-887589"></a>

## vrpn_FunctionGenerator_Remote::requestStart

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 356 · prototype

```
int vrpn_FunctionGenerator_Remote::requestStart()
```

Реализация для этой записи пока не установлена.

<a id="sym-887590"></a>

## vrpn_FunctionGenerator_Remote::requestStop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 357 · prototype

```
int vrpn_FunctionGenerator_Remote::requestStop()
```

Реализация для этой записи пока не установлена.

<a id="sym-887591"></a>

## vrpn_FunctionGenerator_Remote::requestSampleRate

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 358 · prototype

```
int vrpn_FunctionGenerator_Remote::requestSampleRate(const vrpn_float32 rate)
```

Реализация для этой записи пока не установлена.

<a id="sym-887592"></a>

## vrpn_FunctionGenerator_Remote::requestInterpreterDescription

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 359 · prototype

```
int vrpn_FunctionGenerator_Remote::requestInterpreterDescription()
```

Реализация для этой записи пока не установлена.

<a id="sym-887593"></a>

## vrpn_FunctionGenerator_Remote::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 361 · prototype

```
void vrpn_FunctionGenerator_Remote::mainloop()
```

Реализация для этой записи пока не установлена.

<a id="sym-887594"></a>

## vrpn_FunctionGenerator_Remote::register_channel_reply_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 364 · prototype

```
int vrpn_FunctionGenerator_Remote::register_channel_reply_handler(void * userdata,vrpn_FUNCTION_CHANGE_REPLY_HANDLER handler)
```

Комментарий исходника

```
(un)Register a callback handler to handle a channel reply
```

<a id="sym-887595"></a>

## vrpn_FunctionGenerator_Remote::unregister_channel_reply_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 366 · prototype

```
int vrpn_FunctionGenerator_Remote::unregister_channel_reply_handler(void * userdata,vrpn_FUNCTION_CHANGE_REPLY_HANDLER handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-887596"></a>

## vrpn_FunctionGenerator_Remote::register_start_reply_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 370 · prototype

```
int vrpn_FunctionGenerator_Remote::register_start_reply_handler(void * userdata,vrpn_FUNCTION_START_REPLY_HANDLER handler)
```

Комментарий исходника

```
(un)Register a callback handler to handle a start reply
```

<a id="sym-887597"></a>

## vrpn_FunctionGenerator_Remote::unregister_start_reply_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 372 · prototype

```
int vrpn_FunctionGenerator_Remote::unregister_start_reply_handler(void * userdata,vrpn_FUNCTION_START_REPLY_HANDLER handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-887598"></a>

## vrpn_FunctionGenerator_Remote::register_stop_reply_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 376 · prototype

```
int vrpn_FunctionGenerator_Remote::register_stop_reply_handler(void * userdata,vrpn_FUNCTION_STOP_REPLY_HANDLER handler)
```

Комментарий исходника

```
(un)Register a callback handler to handle a stop reply
```

<a id="sym-887599"></a>

## vrpn_FunctionGenerator_Remote::unregister_stop_reply_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 378 · prototype

```
int vrpn_FunctionGenerator_Remote::unregister_stop_reply_handler(void * userdata,vrpn_FUNCTION_STOP_REPLY_HANDLER handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-887600"></a>

## vrpn_FunctionGenerator_Remote::register_sample_rate_reply_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 382 · prototype

```
int vrpn_FunctionGenerator_Remote::register_sample_rate_reply_handler(void * userdata,vrpn_FUNCTION_SAMPLE_RATE_REPLY_HANDLER handler)
```

Комментарий исходника

```
(un)Register a callback handler to handle a sample-rate reply
```

<a id="sym-887601"></a>

## vrpn_FunctionGenerator_Remote::unregister_sample_rate_reply_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 384 · prototype

```
int vrpn_FunctionGenerator_Remote::unregister_sample_rate_reply_handler(void * userdata,vrpn_FUNCTION_SAMPLE_RATE_REPLY_HANDLER handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-887602"></a>

## vrpn_FunctionGenerator_Remote::register_interpreter_reply_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 388 · prototype

```
int vrpn_FunctionGenerator_Remote::register_interpreter_reply_handler(void * userdata,vrpn_FUNCTION_INTERPRETER_REPLY_HANDLER handler)
```

Комментарий исходника

```
(un)Register a callback handler to handle an interpreter message
```

<a id="sym-887603"></a>

## vrpn_FunctionGenerator_Remote::unregister_interpreter_reply_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 390 · prototype

```
int vrpn_FunctionGenerator_Remote::unregister_interpreter_reply_handler(void * userdata,vrpn_FUNCTION_INTERPRETER_REPLY_HANDLER handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-887604"></a>

## vrpn_FunctionGenerator_Remote::register_error_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 393 · prototype

```
int vrpn_FunctionGenerator_Remote::register_error_handler(void * userdata,vrpn_FUNCTION_ERROR_HANDLER handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-887605"></a>

## vrpn_FunctionGenerator_Remote::unregister_error_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 395 · prototype

```
int vrpn_FunctionGenerator_Remote::unregister_error_handler(void * userdata,vrpn_FUNCTION_ERROR_HANDLER handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-887606"></a>

## vrpn_FunctionGenerator_Remote::handle_channelReply_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 398 · prototype

```
int VRPN_CALLBACK vrpn_FunctionGenerator_Remote::handle_channelReply_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887607"></a>

## vrpn_FunctionGenerator_Remote::handle_startReply_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 399 · prototype

```
int VRPN_CALLBACK vrpn_FunctionGenerator_Remote::handle_startReply_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887608"></a>

## vrpn_FunctionGenerator_Remote::handle_stopReply_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 400 · prototype

```
int VRPN_CALLBACK vrpn_FunctionGenerator_Remote::handle_stopReply_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887609"></a>

## vrpn_FunctionGenerator_Remote::handle_sampleRateReply_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 401 · prototype

```
int VRPN_CALLBACK vrpn_FunctionGenerator_Remote::handle_sampleRateReply_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887610"></a>

## vrpn_FunctionGenerator_Remote::handle_interpreterReply_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 402 · prototype

```
int VRPN_CALLBACK vrpn_FunctionGenerator_Remote::handle_interpreterReply_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887611"></a>

## vrpn_FunctionGenerator_Remote::handle_error_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 403 · prototype

```
int VRPN_CALLBACK vrpn_FunctionGenerator_Remote::handle_error_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887612"></a>

## vrpn_FunctionGenerator_Remote::decode_channel_reply

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 414 · prototype

```
vrpn_int32 vrpn_FunctionGenerator_Remote::decode_channel_reply(const char * buf,const vrpn_int32 len,vrpn_uint32 & channelNum)
```

Реализация для этой записи пока не установлена.

<a id="sym-887613"></a>

## vrpn_FunctionGenerator_Remote::decode_start_reply

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 415 · prototype

```
vrpn_int32 vrpn_FunctionGenerator_Remote::decode_start_reply(const char * buf,const vrpn_int32 len,vrpn_bool & isStarted)
```

Реализация для этой записи пока не установлена.

<a id="sym-887614"></a>

## vrpn_FunctionGenerator_Remote::decode_stop_reply

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 416 · prototype

```
vrpn_int32 vrpn_FunctionGenerator_Remote::decode_stop_reply(const char * buf,const vrpn_int32 len,vrpn_bool & isStopped)
```

Реализация для этой записи пока не установлена.

<a id="sym-887615"></a>

## vrpn_FunctionGenerator_Remote::decode_sampleRate_reply

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 417 · prototype

```
vrpn_int32 vrpn_FunctionGenerator_Remote::decode_sampleRate_reply(const char * buf,const vrpn_int32 len)
```

Реализация для этой записи пока не установлена.

<a id="sym-887616"></a>

## vrpn_FunctionGenerator_Remote::decode_interpreterDescription_reply

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 418 · prototype

```
vrpn_int32 vrpn_FunctionGenerator_Remote::decode_interpreterDescription_reply(const char * buf,const vrpn_int32 len,char ** desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-887617"></a>

## vrpn_FunctionGenerator_Remote::decode_error_reply

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 419 · prototype

```
vrpn_int32 vrpn_FunctionGenerator_Remote::decode_error_reply(const char * buf,const vrpn_int32 len,FGError & error,vrpn_int32 & channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-887618"></a>

## vrpn_FunctionGenerator_Remote::encode_channel

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 421 · prototype

```
vrpn_int32 vrpn_FunctionGenerator_Remote::encode_channel(char ** buf,vrpn_int32 & len,const vrpn_uint32 channelNum,const vrpn_FunctionGenerator_channel * channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-887619"></a>

## vrpn_FunctionGenerator_Remote::encode_channel_request

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 423 · prototype

```
vrpn_int32 vrpn_FunctionGenerator_Remote::encode_channel_request(char ** buf,vrpn_int32 & len,const vrpn_uint32 channelNum)
```

Реализация для этой записи пока не установлена.

<a id="sym-887620"></a>

## vrpn_FunctionGenerator_Remote::encode_sampleRate_request

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_FunctionGenerator.h, строка 424 · prototype

```
vrpn_int32 vrpn_FunctionGenerator_Remote::encode_sampleRate_request(char ** buf,vrpn_int32 & len,const vrpn_float32 sampleRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-887621"></a>

## vrpn_Imager_Channel::vrpn_Imager_Channel

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 62 · function

```
vrpn_Imager_Channel::vrpn_Imager_Channel(void)
```

AST · строки 62–70

```
64 Записывает в name[0] значение '\0'
65 Записывает в units[0] значение '\0'
66 Записывает в minVal значение maxVal = 0.0
67 Записывает в scale значение 1
68 Записывает в offset значение 0
69 Записывает в d_compression значение NONE
```

<a id="sym-887622"></a>

## vrpn_Imager_Channel::buffer

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 83 · function

```
bool vrpn_Imager_Channel::buffer(char ** insertPt,vrpn_int32 * buflen) const
```

AST · строки 83–97

```
85 Если (vrpn_buffer(insertPt, buflen, minVal) || vrpn_buffer(insertPt, buflen, maxVal) || vrpn_buffer(insertPt, buflen, offset) || vrpn_buffer(insertPt, buflen, scale) || vrpn_buffer(insertPt, buflen, (vrpn_uint32)d_compression) || vrpn_buffer(insertPt, buflen, name, sizeof(name)) || vrpn_buffer(insertPt, buflen, units, sizeof(units)))
92   Возвращает false
94 Иначе
95   Возвращает true
```

<a id="sym-887623"></a>

## vrpn_Imager_Channel::unbuffer

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 99 · function

```
bool vrpn_Imager_Channel::unbuffer(const char ** buffer)
```

AST · строки 99–113

```
101 Объявляет — vrpn_uint32 compression;
102 Если (vrpn_unbuffer(buffer, &minVal) || vrpn_unbuffer(buffer, &maxVal) || vrpn_unbuffer(buffer, &offset) || vrpn_unbuffer(buffer, &scale) || vrpn_unbuffer(buffer, &compression) || vrpn_unbuffer(buffer, name, sizeof(name)) || vrpn_unbuffer(buffer, units, sizeof(units)))
107   Возвращает false
109 Иначе
110   Записывает в d_compression значение (ChannelCompression)compression
111   Возвращает true
```

<a id="sym-887624"></a>

## vrpn_Imager::vrpn_Imager

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 122 · prototype

```
vrpn_Imager::vrpn_Imager(const char * name,vrpn_Connection * c=NULL)
```

Вхождение вызова · строки 122–122

```
122 В теле другой функции вызывается vrpn_Imager(const char *name, vrpn_Connection *c = NULL). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887625"></a>

## vrpn_Imager::nRows

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 125 · function

```
vrpn_int32 vrpn_Imager::nRows(void) const
```

AST · строки 125–125

```
125 Возвращает d_nRows
```

<a id="sym-887626"></a>

## vrpn_Imager::nCols

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 126 · function

```
vrpn_int32 vrpn_Imager::nCols(void) const
```

AST · строки 126–126

```
126 Возвращает d_nCols
```

<a id="sym-887627"></a>

## vrpn_Imager::nDepth

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 127 · function

```
vrpn_int32 vrpn_Imager::nDepth(void) const
```

AST · строки 127–127

```
127 Возвращает d_nDepth
```

<a id="sym-887628"></a>

## vrpn_Imager::nChannels

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 128 · function

```
vrpn_int32 vrpn_Imager::nChannels(void) const
```

AST · строки 128–128

```
128 Возвращает d_nChannels
```

<a id="sym-887629"></a>

## vrpn_Imager::register_types

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 137 · prototype

```
int vrpn_Imager::register_types(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887630"></a>

## vrpn_Imager_Server::vrpn_Imager_Server

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 161 · prototype

```
vrpn_Imager_Server::vrpn_Imager_Server(const char * name,vrpn_Connection * c,vrpn_int32 nCols,vrpn_int32 nRows,vrpn_int32 nDepth=1)
```

Вхождение вызова · строки 161–162

```
161 В теле другой функции вызывается vrpn_Imager_Server(const char *name, vrpn_Connection *c, vrpn_int32 nCols, vrpn_int32 nRows, vrpn_int32 nDepth = 1). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887631"></a>

## vrpn_Imager_Server::add_channel

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 166 · prototype

```
int vrpn_Imager_Server::add_channel(const char * name,const char * units="unsigned8bit",vrpn_float32 minVal=0,vrpn_float32 maxVal=255,vrpn_float32 scale=1,vrpn_float32 offset=0)
```

Комментарий исходника

```
Add a channel to the server, returns index of the channel or -1 on
failure.
```

<a id="sym-887632"></a>

## vrpn_Imager_Server::send_begin_frame

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 176 · prototype

```
bool vrpn_Imager_Server::send_begin_frame(const vrpn_uint16 cMin,const vrpn_uint16 cMax,const vrpn_uint16 rMin,const vrpn_uint16 rMax,const vrpn_uint16 dMin=0,const vrpn_uint16 dMax=0,const struct timeval * time=NULL)
```

Комментарий исходника

```
Servers must send begin/end frame pairs around contiguous sections of
the image
to provide hints to the client about when to refresh displays and such.
If they can determine when frames are missed, they should also send a
description of missed frames, telling how many are skipped (default of
zero means "some but don't know how many").
```

<a id="sym-887633"></a>

## vrpn_Imager_Server::send_end_frame

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 181 · prototype

```
bool vrpn_Imager_Server::send_end_frame(const vrpn_uint16 cMin,const vrpn_uint16 cMax,const vrpn_uint16 rMin,const vrpn_uint16 rMax,const vrpn_uint16 dMin=0,const vrpn_uint16 dMax=0,const struct timeval * time=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-887634"></a>

## vrpn_Imager_Server::send_discarded_frames

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 185 · prototype

```
bool vrpn_Imager_Server::send_discarded_frames(const vrpn_uint16 count=0,const struct timeval * time=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-887635"></a>

## vrpn_Imager_Server::send_region_using_base_pointer

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 194 · prototype

```
bool vrpn_Imager_Server::send_region_using_base_pointer(vrpn_int16 chanIndex,vrpn_uint16 cMin,vrpn_uint16 cMax,vrpn_uint16 rMin,vrpn_uint16 rMax,const vrpn_uint8 * data,vrpn_uint32 colStride,vrpn_uint32 rowStride,vrpn_uint16 nRows=0,bool invert_rows=false,vrpn_uint32 depthStride=0,vrpn_uint16 dMin=0,vrpn_uint16 dMax=0,const struct timeval * time=NULL)
```

Комментарий исходника

```
Pack and send the region as efficiently as possible; strides are in
steps of the element being sent.
These functions each take a pointer to the base of the image to be sent:
its [0,0] element.
If rows are being inverted, then we need to know how many rows there are
in the total image.
```

<a id="sym-887636"></a>

## vrpn_Imager_Server::send_region_using_base_pointer

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 201 · prototype

```
bool vrpn_Imager_Server::send_region_using_base_pointer(vrpn_int16 chanIndex,vrpn_uint16 cMin,vrpn_uint16 cMax,vrpn_uint16 rMin,vrpn_uint16 rMax,const vrpn_uint16 * data,vrpn_uint32 colStride,vrpn_uint32 rowStride,vrpn_uint16 nRows=0,bool invert_rows=false,vrpn_uint32 depthStride=0,vrpn_uint16 dMin=0,vrpn_uint16 dMax=0,const struct timeval * time=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-887637"></a>

## vrpn_Imager_Server::send_region_using_base_pointer

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 208 · prototype

```
bool vrpn_Imager_Server::send_region_using_base_pointer(vrpn_int16 chanIndex,vrpn_uint16 cMin,vrpn_uint16 cMax,vrpn_uint16 rMin,vrpn_uint16 rMax,const vrpn_float32 * data,vrpn_uint32 colStride,vrpn_uint32 rowStride,vrpn_uint16 nRows=0,bool invert_rows=false,vrpn_uint32 depthStride=0,vrpn_uint16 dMin=0,vrpn_uint16 dMax=0,const struct timeval * time=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-887638"></a>

## vrpn_Imager_Server::send_region_using_first_pointer

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 228 · prototype

```
bool vrpn_Imager_Server::send_region_using_first_pointer(vrpn_int16 chanIndex,vrpn_uint16 cMin,vrpn_uint16 cMax,vrpn_uint16 rMin,vrpn_uint16 rMax,const vrpn_uint8 * data,vrpn_uint32 colStride,vrpn_uint32 rowStride,vrpn_uint16 nRows=0,bool invert_rows=false,vrpn_uint32 depthStride=0,vrpn_uint16 dMin=0,vrpn_uint16 dMax=0,const struct timeval * time=NULL)
```

Комментарий исходника

```
Pack and send the region as efficiently as possible; strides are in
steps of the element being sent.
These functions each take a pointer to the first of the data values to be
sent.  This is a
pointer to the [cMin, rMin] element of the image to be sent.  Note that
if the Y value is inverted,
this will NOT be a pointer to the beginning of the data block, but rather
the the beginning of
the last line in the data block.  Note that rowStride will be less than
the number of rows in the
whole image if the data is tightly packed into a block and the region
does not cover all columns.
```

<a id="sym-887639"></a>

## vrpn_Imager_Server::send_region_using_first_pointer

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 235 · prototype

```
bool vrpn_Imager_Server::send_region_using_first_pointer(vrpn_int16 chanIndex,vrpn_uint16 cMin,vrpn_uint16 cMax,vrpn_uint16 rMin,vrpn_uint16 rMax,const vrpn_uint16 * data,vrpn_uint32 colStride,vrpn_uint32 rowStride,vrpn_uint16 nRows=0,bool invert_rows=false,vrpn_uint32 depthStride=0,vrpn_uint16 dMin=0,vrpn_uint16 dMax=0,const struct timeval * time=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-887640"></a>

## vrpn_Imager_Server::send_region_using_first_pointer

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 242 · prototype

```
bool vrpn_Imager_Server::send_region_using_first_pointer(vrpn_int16 chanIndex,vrpn_uint16 cMin,vrpn_uint16 cMax,vrpn_uint16 rMin,vrpn_uint16 rMax,const vrpn_float32 * data,vrpn_uint32 colStride,vrpn_uint32 rowStride,vrpn_uint16 nRows=0,bool invert_rows=false,vrpn_uint32 depthStride=0,vrpn_uint16 dMin=0,vrpn_uint16 dMax=0,const struct timeval * time=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-887641"></a>

## vrpn_Imager_Server::set_resolution

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 252 · prototype

```
bool vrpn_Imager_Server::set_resolution(vrpn_int32 nCols,vrpn_int32 nRows,vrpn_int32 nDepth=1)
```

Комментарий исходника

```
Set the resolution to a different value than it had been before.
Returns true on success.
```

<a id="sym-887642"></a>

## vrpn_Imager_Server::send_description

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 257 · prototype

```
bool vrpn_Imager_Server::send_description(void)
```

Комментарий исходника

```
Sends a description of the imager so the remote can process the region
messages
```

<a id="sym-887643"></a>

## vrpn_Imager_Server::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 260 · prototype

```
void vrpn_Imager_Server::mainloop(void)
```

Комментарий исходника

```
Handle baseclass ping/pong messages
```

<a id="sym-887644"></a>

## vrpn_Imager_Server::handle_ping_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 273 · prototype

```
int VRPN_CALLBACK vrpn_Imager_Server::handle_ping_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887645"></a>

## vrpn_Imager_Server::handle_throttle_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 277 · prototype

```
int VRPN_CALLBACK vrpn_Imager_Server::handle_throttle_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887646"></a>

## vrpn_Imager_Server::handle_last_drop_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 279 · prototype

```
int VRPN_CALLBACK vrpn_Imager_Server::handle_last_drop_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887647"></a>

## vrpn_ImagerPose::vrpn_ImagerPose

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 284 · prototype

```
vrpn_ImagerPose::vrpn_ImagerPose(const char * name,vrpn_Connection * c=NULL)
```

Вхождение вызова · строки 284–284

```
284 В теле другой функции вызывается vrpn_ImagerPose(const char *name, vrpn_Connection *c = NULL). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887648"></a>

## vrpn_ImagerPose::get_origin

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 290 · function

```
void vrpn_ImagerPose::get_origin(vrpn_float64 * origin) const
```

AST · строки 290–293

```
292 Вызывает memcpy(origin, d_origin, sizeof(d_origin))
```

<a id="sym-887649"></a>

## vrpn_ImagerPose::get_dCol

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 300 · function

```
void vrpn_ImagerPose::get_dCol(vrpn_float64 * dCol) const
```

AST · строки 300–303

```
302 Вызывает memcpy(dCol, d_dCol, sizeof(d_dCol))
```

<a id="sym-887650"></a>

## vrpn_ImagerPose::get_dRow

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 309 · function

```
void vrpn_ImagerPose::get_dRow(vrpn_float64 * dRow) const
```

AST · строки 309–312

```
311 Вызывает memcpy(dRow, d_dRow, sizeof(d_dRow))
```

<a id="sym-887651"></a>

## vrpn_ImagerPose::get_dDepth

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 319 · function

```
void vrpn_ImagerPose::get_dDepth(vrpn_float64 * dDepth) const
```

AST · строки 319–322

```
321 Вызывает memcpy(dDepth, d_dDepth, sizeof(d_dDepth))
```

<a id="sym-887652"></a>

## vrpn_ImagerPose::compute_pixel_center

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 330 · prototype

```
bool vrpn_ImagerPose::compute_pixel_center(vrpn_float64 * center,const vrpn_Imager & image,vrpn_uint16 col,vrpn_uint16 row,vrpn_uint16 depth=0)
```

Комментарий исходника

```
This will return the location of the center of the specified
pixel within the image, assuming that the image covers the
space described by this imagerpose.  Note that none of the pixel
centers will be at the end of the space, except where the image
has no dimension (Z for a 2D image).  Returns false if there is
a problem (coordinates out of bounds).
```

<a id="sym-887653"></a>

## vrpn_ImagerPose::register_types

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 341 · prototype

```
int vrpn_ImagerPose::register_types(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887654"></a>

## vrpn_ImagerPose_Server::vrpn_ImagerPose_Server

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 348 · prototype

```
vrpn_ImagerPose_Server::vrpn_ImagerPose_Server(const char * name,const vrpn_float64 origin[3],const vrpn_float64 dCol[3],const vrpn_float64 dRow[3],const vrpn_float64 * dDepth=NULL,vrpn_Connection * c=NULL)
```

Вхождение вызова · строки 348–352

```
348 В теле другой функции вызывается vrpn_ImagerPose_Server(const char *name, const vrpn_float64 origin[3], const vrpn_float64 dCol[3], const vrpn_float64 dRow[3], const vrpn_float64 *dDepth = NULL, vrpn_Connection *c = NULL). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887655"></a>

## vrpn_ImagerPose_Server::set_range

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 355 · prototype

```
bool vrpn_ImagerPose_Server::set_range(const vrpn_float64 origin[3],const vrpn_float64 dCol[3],const vrpn_float64 dRow[3],const vrpn_float64 * dDepth=NULL)
```

Комментарий исходника

```
Set the range or units.  Return true on success.
```

<a id="sym-887656"></a>

## vrpn_ImagerPose_Server::send_description

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 361 · prototype

```
bool vrpn_ImagerPose_Server::send_description(void)
```

Комментарий исходника

```
Sends a description of the imager so the remote can process the region
messages
```

<a id="sym-887657"></a>

## vrpn_ImagerPose_Server::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 364 · prototype

```
void vrpn_ImagerPose_Server::mainloop(void)
```

Комментарий исходника

```
Handle baseclass ping/pong messages
```

<a id="sym-887658"></a>

## vrpn_ImagerPose_Server::handle_ping_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 370 · prototype

```
int VRPN_CALLBACK vrpn_ImagerPose_Server::handle_ping_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887659"></a>

## vrpn_Imager_Region::vrpn_Imager_Region

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 449 · function

```
vrpn_Imager_Region::vrpn_Imager_Region(void)
```

AST · строки 449–456

```
451 Записывает в d_chanIndex значение -1
452 Записывает в d_rMin значение d_rMax = d_cMin = d_cMax = 0
453 Записывает в d_valBuf значение NULL
454 Записывает в d_valType значение vrpn_IMAGER_VALTYPE_UNKNOWN
455 Записывает в d_valid значение false
```

<a id="sym-887660"></a>

## vrpn_Imager_Region::getNumVals

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 459 · function

```
vrpn_uint32 vrpn_Imager_Region::getNumVals() const
```

AST · строки 459–467

```
461 Если (!d_valid)
462   Возвращает 0
464 Иначе
465   Возвращает (d_rMax - d_rMin + 1) * (d_cMax - d_cMin + 1)
```

<a id="sym-887661"></a>

## vrpn_Imager_Region::read_unscaled_pixel

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 473 · function

```
bool vrpn_Imager_Region::read_unscaled_pixel(vrpn_uint16 c,vrpn_uint16 r,vrpn_uint8 & val,vrpn_uint16 d=0) const
```

AST · строки 473–503

```
476 Если (!d_valid || (c < d_cMin) || (c > d_cMax) || (r < d_rMin) || (r > d_rMax))
478   Вызывает fprintf(stderr, "vrpn_Imager_Region::read_unscaled_pixel(): " "Invalid region or out of range\n")
480   Возвращает false
482 Иначе
483   Если (d_valType != vrpn_IMAGER_VALTYPE_UINT8)
484     Вызывает fprintf(stderr, "XXX " "vrpn_Imager_Region::read_unscaled_pixel(): " "Transcoding not implemented yet\n")
487     Возвращает false
489   Иначе
494     Записывает в val значение ((const vrpn_uint8 *) d_valBuf)[(c - d_cMin) + (d_cMax - d_cMin + 1) * ((r - d_rMin) + (d - d_dMin) * (d_rMax - d_rMin + 1))]
502 Возвращает true
```

<a id="sym-887662"></a>

## vrpn_Imager_Region::read_unscaled_pixel

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 509 · function

```
bool vrpn_Imager_Region::read_unscaled_pixel(vrpn_uint16 c,vrpn_uint16 r,vrpn_uint16 & val,vrpn_uint16 d=0) const
```

AST · строки 509–546

```
512 Если (!d_valid || (d < d_dMin) || (d > d_dMax) || (c < d_cMin) || (c > d_cMax) || (r < d_rMin) || (r > d_rMax))
514   Вызывает fprintf(stderr, "vrpn_Imager_Region::read_unscaled_pixel(): " "Invalid region or out of range\n")
516   Возвращает false
518 Иначе
519   Если ((d_valType != vrpn_IMAGER_VALTYPE_UINT16) && (d_valType != vrpn_IMAGER_VALTYPE_UINT12IN16))
521     Вызывает fprintf(stderr, "XXX " "vrpn_Imager_Region::read_unscaled_pixel(): " "Transcoding not implemented yet\n")
524     Возвращает false
526   Иначе
526     Если (vrpn_big_endian)
527       Вызывает fprintf(stderr, "XXX " "vrpn_Imager_Region::read_unscaled_pixel(): " "Not implemented on big-endian yet\n")
530       Возвращает false
532     Иначе
537       Записывает в val значение ((const vrpn_uint16 *) d_valBuf)[(c - d_cMin) + (d_cMax - d_cMin + 1) * ((r - d_rMin) + (d - d_dMin) * (d_rMax - d_rMin + 1))]
545 Возвращает true
```

<a id="sym-887663"></a>

## vrpn_Imager_Region::read_unscaled_pixel

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 552 · function

```
bool vrpn_Imager_Region::read_unscaled_pixel(vrpn_uint16 c,vrpn_uint16 r,vrpn_float32 & val,vrpn_uint16 d=0) const
```

AST · строки 552–588

```
555 Если (!d_valid || (d < d_dMin) || (d > d_dMax) || (c < d_cMin) || (c > d_cMax) || (r < d_rMin) || (r > d_rMax))
557   Вызывает fprintf(stderr, "vrpn_Imager_Region::read_unscaled_pixel(): " "Invalid region or out of range\n")
559   Возвращает false
561 Иначе
562   Если (d_valType != vrpn_IMAGER_VALTYPE_FLOAT32)
563     Вызывает fprintf(stderr, "XXX " "vrpn_Imager_Region::read_unscaled_pixel(): " "Transcoding not implemented yet\n")
566     Возвращает false
568   Иначе
568     Если (vrpn_big_endian)
569       Вызывает fprintf(stderr, "XXX " "vrpn_Imager_Region::read_unscaled_pixel(): " "Not implemented on big-endian yet\n")
572       Возвращает false
574     Иначе
579       Записывает в val значение ((const vrpn_float32 *) d_valBuf)[(c - d_cMin) + (d_cMax - d_cMin + 1) * ((r - d_rMin) + (d - d_dMin) * (d_rMax - d_rMin + 1))]
587 Возвращает true
```

<a id="sym-887664"></a>

## vrpn_Imager_Region::decode_unscaled_region_using_base_pointer

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 592 · prototype

```
bool vrpn_Imager_Region::decode_unscaled_region_using_base_pointer(vrpn_uint8 * data,vrpn_uint32 colStride,vrpn_uint32 rowStride,vrpn_uint32 depthStride=0,vrpn_uint16 nRows=0,bool invert_rows=false,unsigned repeat=1) const
```

Комментарий исходника

```
Bulk read routines to copy the whole region right into user structures as
efficiently as possible.
```

<a id="sym-887665"></a>

## vrpn_Imager_Region::decode_unscaled_region_using_base_pointer

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 597 · prototype

```
bool vrpn_Imager_Region::decode_unscaled_region_using_base_pointer(vrpn_uint16 * data,vrpn_uint32 colStride,vrpn_uint32 rowStride,vrpn_uint32 depthStride=0,vrpn_uint16 nRows=0,bool invert_rows=false,unsigned repeat=1) const
```

Комментарий исходника

```
This routine also reads 12-bits-in-16-bit values.
```

<a id="sym-887666"></a>

## vrpn_Imager_Region::decode_unscaled_region_using_base_pointer

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 601 · prototype

```
bool vrpn_Imager_Region::decode_unscaled_region_using_base_pointer(vrpn_float32 * data,vrpn_uint32 colStride,vrpn_uint32 rowStride,vrpn_uint32 depthStride=0,vrpn_uint16 nRows=0,bool invert_rows=false,unsigned repeat=1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-887667"></a>

## vrpn_Imager_Region::get_val_type

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 611 · function

```
vrpn_uint16 vrpn_Imager_Region::get_val_type(void) const
```

AST · строки 611–611

```
611 Возвращает d_valType
```

<a id="sym-887668"></a>

## vrpn_Imager_Remote::vrpn_Imager_Remote

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 628 · prototype

```
vrpn_Imager_Remote::vrpn_Imager_Remote(const char * name,vrpn_Connection * c=NULL)
```

Вхождение вызова · строки 628–628

```
628 В теле другой функции вызывается vrpn_Imager_Remote(const char *name, vrpn_Connection *c = NULL). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887669"></a>

## vrpn_Imager_Remote::register_region_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 632 · function

```
int vrpn_Imager_Remote::register_region_handler(void * userdata,vrpn_IMAGERREGIONHANDLER handler)
```

Возвращает результат d_region_list.register_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 632–636

```
635 Возвращает d_region_list.register_handler(userdata, handler)
```

<a id="sym-887670"></a>

## vrpn_Imager_Remote::unregister_region_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 637 · function

```
int vrpn_Imager_Remote::unregister_region_handler(void * userdata,vrpn_IMAGERREGIONHANDLER handler)
```

Возвращает результат d_region_list.unregister_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 637–641

```
640 Возвращает d_region_list.unregister_handler(userdata, handler)
```

<a id="sym-887671"></a>

## vrpn_Imager_Remote::register_description_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 646 · function

```
int vrpn_Imager_Remote::register_description_handler(void * userdata,vrpn_IMAGERDESCRIPTIONHANDLER handler)
```

Возвращает результат d_description_list.register_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 646–650

```
649 Возвращает d_description_list.register_handler(userdata, handler)
```

<a id="sym-887672"></a>

## vrpn_Imager_Remote::unregister_description_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 652 · function

```
int vrpn_Imager_Remote::unregister_description_handler(void * userdata,vrpn_IMAGERDESCRIPTIONHANDLER handler)
```

Возвращает результат d_description_list.unregister_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 652–656

```
655 Возвращает d_description_list.unregister_handler(userdata, handler)
```

<a id="sym-887673"></a>

## vrpn_Imager_Remote::register_begin_frame_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 660 · function

```
int vrpn_Imager_Remote::register_begin_frame_handler(void * userdata,vrpn_IMAGERBEGINFRAMEHANDLER handler)
```

Возвращает результат d_begin_frame_list.register_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 660–664

```
663 Возвращает d_begin_frame_list.register_handler(userdata, handler)
```

<a id="sym-887674"></a>

## vrpn_Imager_Remote::unregister_begin_frame_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 666 · function

```
int vrpn_Imager_Remote::unregister_begin_frame_handler(void * userdata,vrpn_IMAGERBEGINFRAMEHANDLER handler)
```

Возвращает результат d_begin_frame_list.unregister_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 666–670

```
669 Возвращает d_begin_frame_list.unregister_handler(userdata, handler)
```

<a id="sym-887675"></a>

## vrpn_Imager_Remote::register_end_frame_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 673 · function

```
int vrpn_Imager_Remote::register_end_frame_handler(void * userdata,vrpn_IMAGERENDFRAMEHANDLER handler)
```

Возвращает результат d_end_frame_list.register_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 673–677

```
676 Возвращает d_end_frame_list.register_handler(userdata, handler)
```

<a id="sym-887676"></a>

## vrpn_Imager_Remote::unregister_end_frame_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 678 · function

```
int vrpn_Imager_Remote::unregister_end_frame_handler(void * userdata,vrpn_IMAGERENDFRAMEHANDLER handler)
```

Возвращает результат d_end_frame_list.unregister_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 678–682

```
681 Возвращает d_end_frame_list.unregister_handler(userdata, handler)
```

<a id="sym-887677"></a>

## vrpn_Imager_Remote::register_discarded_frames_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 687 · function

```
int vrpn_Imager_Remote::register_discarded_frames_handler(void * userdata,vrpn_IMAGERDISCARDEDFRAMESHANDLER handler)
```

Возвращает результат d_discarded_frames_list.register_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 687–691

```
690 Возвращает d_discarded_frames_list.register_handler(userdata, handler)
```

<a id="sym-887678"></a>

## vrpn_Imager_Remote::unregister_discarded_frames_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 692 · function

```
int vrpn_Imager_Remote::unregister_discarded_frames_handler(void * userdata,vrpn_IMAGERDISCARDEDFRAMESHANDLER handler)
```

Возвращает результат d_discarded_frames_list.unregister_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 692–696

```
695 Возвращает d_discarded_frames_list.unregister_handler(userdata, handler)
```

<a id="sym-887679"></a>

## vrpn_Imager_Remote::throttle_sender

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 707 · prototype

```
bool vrpn_Imager_Remote::throttle_sender(vrpn_int32 N)
```

Комментарий исходника

```
Request that the server send at most N more frames until a new request
is sent.
This is used to throttle senders that are incurring lots of latency by
filling
the network with packets and blocking.  The next request for "N" will add
onto
the request.  Sending "-1" means to send continuously as fast as
possible,
which is the default.
```

<a id="sym-887680"></a>

## vrpn_Imager_Remote::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 723 · prototype

```
void vrpn_Imager_Remote::mainloop(void)
```

Комментарий исходника

```
Call this each time through the program's main loop
```

<a id="sym-887681"></a>

## vrpn_Imager_Remote::channel

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 727 · prototype

```
const vrpn_Imager_Channel * vrpn_Imager_Remote::channel(unsigned chanNum) const
```

Комментарий исходника

```
Accessors for the member variables: can be queried in the handler for
object changes
```

<a id="sym-887682"></a>

## vrpn_Imager_Remote::is_description_valid

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 730 · function

```
bool vrpn_Imager_Remote::is_description_valid()
```

AST · строки 730–730

```
730 Возвращает d_got_description
```

<a id="sym-887683"></a>

## vrpn_Imager_Remote::handle_region_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 743 · prototype

```
int VRPN_CALLBACK vrpn_Imager_Remote::handle_region_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887684"></a>

## vrpn_Imager_Remote::handle_description_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 747 · prototype

```
int VRPN_CALLBACK vrpn_Imager_Remote::handle_description_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887685"></a>

## vrpn_Imager_Remote::handle_connection_dropped_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 751 · prototype

```
int VRPN_CALLBACK vrpn_Imager_Remote::handle_connection_dropped_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887686"></a>

## vrpn_Imager_Remote::handle_begin_frame_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 755 · prototype

```
int VRPN_CALLBACK vrpn_Imager_Remote::handle_begin_frame_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887687"></a>

## vrpn_Imager_Remote::handle_end_frame_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 759 · prototype

```
int VRPN_CALLBACK vrpn_Imager_Remote::handle_end_frame_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887688"></a>

## vrpn_Imager_Remote::handle_discarded_frames_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 763 · prototype

```
int VRPN_CALLBACK vrpn_Imager_Remote::handle_discarded_frames_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887689"></a>

## vrpn_ImagerPose_Remote::vrpn_ImagerPose_Remote

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 775 · prototype

```
vrpn_ImagerPose_Remote::vrpn_ImagerPose_Remote(const char * name,vrpn_Connection * c=NULL)
```

Вхождение вызова · строки 775–775

```
775 В теле другой функции вызывается vrpn_ImagerPose_Remote(const char *name, vrpn_Connection *c = NULL). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887690"></a>

## vrpn_ImagerPose_Remote::register_description_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 780 · function

```
int vrpn_ImagerPose_Remote::register_description_handler(void * userdata,vrpn_IMAGERDESCRIPTIONHANDLER handler)
```

Возвращает результат d_description_list.register_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 780–784

```
783 Возвращает d_description_list.register_handler(userdata, handler)
```

<a id="sym-887691"></a>

## vrpn_ImagerPose_Remote::unregister_description_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 786 · function

```
int vrpn_ImagerPose_Remote::unregister_description_handler(void * userdata,vrpn_IMAGERDESCRIPTIONHANDLER handler)
```

Возвращает результат d_description_list.unregister_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 786–790

```
789 Возвращает d_description_list.unregister_handler(userdata, handler)
```

<a id="sym-887692"></a>

## vrpn_ImagerPose_Remote::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 793 · prototype

```
void vrpn_ImagerPose_Remote::mainloop(void)
```

Комментарий исходника

```
Call this each time through the program's main loop
```

<a id="sym-887693"></a>

## vrpn_ImagerPose_Remote::handle_description_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Imager.h, строка 801 · prototype

```
int VRPN_CALLBACK vrpn_ImagerPose_Remote::handle_description_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887694"></a>

## vrpn_LamportTimestamp::vrpn_LamportTimestamp

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_LamportClock.h, строка 20 · prototype

```
vrpn_LamportTimestamp::vrpn_LamportTimestamp(int vectorLength,vrpn_uint32 * vector)
```

Вхождение вызова · строки 20–20

```
20 В теле другой функции вызывается vrpn_LamportTimestamp (int vectorLength, vrpn_uint32 * vector). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887695"></a>

## vrpn_LamportTimestamp::vrpn_LamportTimestamp

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_LamportClock.h, строка 21 · prototype

```
vrpn_LamportTimestamp::vrpn_LamportTimestamp(const vrpn_LamportTimestamp &)
```

Реализация для этой записи пока не установлена.

<a id="sym-887696"></a>

## vrpn_LamportTimestamp::~vrpn_LamportTimestamp

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_LamportClock.h, строка 22 · prototype

```
vrpn_LamportTimestamp::~vrpn_LamportTimestamp(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887697"></a>

## vrpn_LamportTimestamp::operator =

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_LamportClock.h, строка 24 · prototype

```
vrpn_LamportTimestamp & vrpn_LamportTimestamp::operator =(const vrpn_LamportTimestamp &)
```

Реализация для этой записи пока не установлена.

<a id="sym-887698"></a>

## vrpn_LamportTimestamp::operator <

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_LamportClock.h, строка 30 · prototype

```
vrpn_bool vrpn_LamportTimestamp::operator <(const vrpn_LamportTimestamp & r) const
```

Реализация для этой записи пока не установлена.

<a id="sym-887699"></a>

## vrpn_LamportTimestamp::operator [] 

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_LamportClock.h, строка 38 · prototype

```
vrpn_uint32 vrpn_LamportTimestamp::operator [] (int i) const
```

Реализация для этой записи пока не установлена.

<a id="sym-887700"></a>

## vrpn_LamportTimestamp::size

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_LamportClock.h, строка 41 · prototype

```
int vrpn_LamportTimestamp::size(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-887701"></a>

## vrpn_LamportTimestamp::copy

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_LamportClock.h, строка 47 · prototype

```
void vrpn_LamportTimestamp::copy(const vrpn_uint32 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-887702"></a>

## vrpn_LamportTimestamp::vrpn_LamportTimestamp

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_LamportClock.h, строка 54 · prototype

```
vrpn_LamportTimestamp::vrpn_LamportTimestamp(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887703"></a>

## vrpn_LamportClock::vrpn_LamportClock

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_LamportClock.h, строка 64 · prototype

```
vrpn_LamportClock::vrpn_LamportClock(int numHosts,int ourIndex)
```

Вхождение вызова · строки 64–64

```
64 В теле другой функции вызывается vrpn_LamportClock (int numHosts, int ourIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887704"></a>

## vrpn_LamportClock::~vrpn_LamportClock

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_LamportClock.h, строка 65 · prototype

```
vrpn_LamportClock::~vrpn_LamportClock(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887705"></a>

## vrpn_LamportClock::receive

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_LamportClock.h, строка 71 · prototype

```
void vrpn_LamportClock::receive(const vrpn_LamportTimestamp &)
```

Реализация для этой записи пока не установлена.

<a id="sym-887706"></a>

## vrpn_LamportClock::getTimestampAndAdvance

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_LamportClock.h, строка 75 · prototype

```
vrpn_LamportTimestamp * vrpn_LamportClock::getTimestampAndAdvance(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887707"></a>

## vrpn_Mutex::vrpn_Mutex

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 23 · prototype

```
vrpn_Mutex::vrpn_Mutex(const char * name,vrpn_Connection * =NULL)
```

Вхождение вызова · строки 23–23

```
23 В теле другой функции вызывается vrpn_Mutex(const char *name, vrpn_Connection * = NULL). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887708"></a>

## vrpn_Mutex::~vrpn_Mutex

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 24 · prototype

```
vrpn_Mutex::~vrpn_Mutex(void)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-887709"></a>

## vrpn_Mutex::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 26 · prototype

```
void vrpn_Mutex::mainloop(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887710"></a>

## vrpn_Mutex::sendRequest

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 40 · prototype

```
void vrpn_Mutex::sendRequest(vrpn_int32 index)
```

Реализация для этой записи пока не установлена.

<a id="sym-887711"></a>

## vrpn_Mutex::sendRelease

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 41 · prototype

```
void vrpn_Mutex::sendRelease(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887712"></a>

## vrpn_Mutex::sendReleaseNotification

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 42 · prototype

```
void vrpn_Mutex::sendReleaseNotification(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887713"></a>

## vrpn_Mutex::sendGrantRequest

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 43 · prototype

```
void vrpn_Mutex::sendGrantRequest(vrpn_int32 index)
```

Реализация для этой записи пока не установлена.

<a id="sym-887714"></a>

## vrpn_Mutex::sendDenyRequest

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 44 · prototype

```
void vrpn_Mutex::sendDenyRequest(vrpn_int32 index)
```

Реализация для этой записи пока не установлена.

<a id="sym-887715"></a>

## vrpn_Mutex_Server::vrpn_Mutex_Server

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 50 · prototype

```
vrpn_Mutex_Server::vrpn_Mutex_Server(const char * name,vrpn_Connection * =NULL)
```

Вхождение вызова · строки 50–50

```
50 В теле другой функции вызывается vrpn_Mutex_Server(const char *name, vrpn_Connection * = NULL). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887716"></a>

## vrpn_Mutex_Server::~vrpn_Mutex_Server

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 51 · prototype

```
vrpn_Mutex_Server::~vrpn_Mutex_Server(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887717"></a>

## vrpn_Mutex_Server::handle_requestIndex

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 61 · prototype

```
int VRPN_CALLBACK vrpn_Mutex_Server::handle_requestIndex(void *,vrpn_HANDLERPARAM)
```

Реализация для этой записи пока не установлена.

<a id="sym-887718"></a>

## vrpn_Mutex_Server::handle_requestMutex

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 62 · prototype

```
int VRPN_CALLBACK vrpn_Mutex_Server::handle_requestMutex(void *,vrpn_HANDLERPARAM)
```

Реализация для этой записи пока не установлена.

<a id="sym-887719"></a>

## vrpn_Mutex_Server::handle_release

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 63 · prototype

```
int VRPN_CALLBACK vrpn_Mutex_Server::handle_release(void *,vrpn_HANDLERPARAM)
```

Реализация для этой записи пока не установлена.

<a id="sym-887720"></a>

## vrpn_Mutex_Server::handle_gotConnection

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 65 · prototype

```
int VRPN_CALLBACK vrpn_Mutex_Server::handle_gotConnection(void *,vrpn_HANDLERPARAM)
```

Реализация для этой записи пока не установлена.

<a id="sym-887721"></a>

## vrpn_Mutex_Server::handle_dropLastConnection

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 67 · prototype

```
int VRPN_CALLBACK vrpn_Mutex_Server::handle_dropLastConnection(void *,vrpn_HANDLERPARAM)
```

Реализация для этой записи пока не установлена.

<a id="sym-887722"></a>

## vrpn_Mutex_Remote::vrpn_Mutex_Remote

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 73 · prototype

```
vrpn_Mutex_Remote::vrpn_Mutex_Remote(const char * name,vrpn_Connection * =NULL)
```

Вхождение вызова · строки 73–73

```
73 В теле другой функции вызывается vrpn_Mutex_Remote(const char *name, vrpn_Connection * = NULL). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887723"></a>

## vrpn_Mutex_Remote::~vrpn_Mutex_Remote

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 74 · prototype

```
vrpn_Mutex_Remote::~vrpn_Mutex_Remote(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887724"></a>

## vrpn_Mutex_Remote::isAvailable

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 78 · prototype

```
vrpn_bool vrpn_Mutex_Remote::isAvailable(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-887725"></a>

## vrpn_Mutex_Remote::isHeldLocally

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 83 · prototype

```
vrpn_bool vrpn_Mutex_Remote::isHeldLocally(void) const
```

Комментарий исходника

```
< True from when release() is called or we receive a release
< message from another process until request() is called or we
< grant the lock to another process in response to its request
< message.
```

<a id="sym-887726"></a>

## vrpn_Mutex_Remote::isHeldRemotely

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 86 · prototype

```
vrpn_bool vrpn_Mutex_Remote::isHeldRemotely(void) const
```

Комментарий исходника

```
< True from when RequestGranted callbacks are triggered until
< release() is called.
```

<a id="sym-887727"></a>

## vrpn_Mutex_Remote::request

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 93 · prototype

```
void vrpn_Mutex_Remote::request(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887728"></a>

## vrpn_Mutex_Remote::release

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 97 · prototype

```
void vrpn_Mutex_Remote::release(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887729"></a>

## vrpn_Mutex_Remote::addRequestGrantedCallback

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 101 · prototype

```
void vrpn_Mutex_Remote::addRequestGrantedCallback(void * userdata,int (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-887730"></a>

## vrpn_Mutex_Remote::addRequestDeniedCallback

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 103 · prototype

```
void vrpn_Mutex_Remote::addRequestDeniedCallback(void * userdata,int (*)(void *))
```

Комментарий исходника

```
< These callbacks are triggered when OUR request is granted.
```

<a id="sym-887731"></a>

## vrpn_Mutex_Remote::addTakeCallback

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 105 · prototype

```
void vrpn_Mutex_Remote::addTakeCallback(void * userdata,int (*)(void *))
```

Комментарий исходника

```
< These callbacks are triggered when OUR request is denied.
```

<a id="sym-887732"></a>

## vrpn_Mutex_Remote::addReleaseCallback

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 107 · prototype

```
void vrpn_Mutex_Remote::addReleaseCallback(void * userdata,int (*)(void *))
```

Комментарий исходника

```
< These callbacks are triggered when ANY peer gets the mutex.
```

<a id="sym-887733"></a>

## vrpn_Mutex_Remote::requestIndex

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 112 · prototype

```
void vrpn_Mutex_Remote::requestIndex(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887734"></a>

## vrpn_Mutex_Remote::handle_grantRequest

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 120 · prototype

```
int VRPN_CALLBACK vrpn_Mutex_Remote::handle_grantRequest(void *,vrpn_HANDLERPARAM)
```

Реализация для этой записи пока не установлена.

<a id="sym-887735"></a>

## vrpn_Mutex_Remote::handle_denyRequest

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 121 · prototype

```
int VRPN_CALLBACK vrpn_Mutex_Remote::handle_denyRequest(void *,vrpn_HANDLERPARAM)
```

Реализация для этой записи пока не установлена.

<a id="sym-887736"></a>

## vrpn_Mutex_Remote::handle_releaseNotification

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 123 · prototype

```
int VRPN_CALLBACK vrpn_Mutex_Remote::handle_releaseNotification(void *,vrpn_HANDLERPARAM)
```

Реализация для этой записи пока не установлена.

<a id="sym-887737"></a>

## vrpn_Mutex_Remote::handle_initialize

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 125 · prototype

```
int VRPN_CALLBACK vrpn_Mutex_Remote::handle_initialize(void *,vrpn_HANDLERPARAM)
```

Реализация для этой записи пока не установлена.

<a id="sym-887738"></a>

## vrpn_Mutex_Remote::handle_gotConnection

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 127 · prototype

```
int VRPN_CALLBACK vrpn_Mutex_Remote::handle_gotConnection(void *,vrpn_HANDLERPARAM)
```

Реализация для этой записи пока не установлена.

<a id="sym-887739"></a>

## vrpn_Mutex_Remote::triggerGrantCallbacks

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 129 · prototype

```
void vrpn_Mutex_Remote::triggerGrantCallbacks(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887740"></a>

## vrpn_Mutex_Remote::triggerDenyCallbacks

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 130 · prototype

```
void vrpn_Mutex_Remote::triggerDenyCallbacks(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887741"></a>

## vrpn_Mutex_Remote::triggerTakeCallbacks

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 131 · prototype

```
void vrpn_Mutex_Remote::triggerTakeCallbacks(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887742"></a>

## vrpn_Mutex_Remote::triggerReleaseCallbacks

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 132 · prototype

```
void vrpn_Mutex_Remote::triggerReleaseCallbacks(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887743"></a>

## vrpn_PeerMutex::vrpn_PeerMutex

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 199 · prototype

```
vrpn_PeerMutex::vrpn_PeerMutex(const char * name,int port,const char * NICaddress=NULL)
```

Вхождение вызова · строки 199–199

```
199 В теле другой функции вызывается vrpn_PeerMutex(const char *name, int port, const char *NICaddress = NULL). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887744"></a>

## vrpn_PeerMutex::~vrpn_PeerMutex

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 202 · prototype

```
vrpn_PeerMutex::~vrpn_PeerMutex(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887745"></a>

## vrpn_PeerMutex::isAvailable

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 207 · prototype

```
vrpn_bool vrpn_PeerMutex::isAvailable(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-887746"></a>

## vrpn_PeerMutex::isHeldLocally

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 212 · prototype

```
vrpn_bool vrpn_PeerMutex::isHeldLocally(void) const
```

Комментарий исходника

```
< True from when release() is called or we receive a release
< message from another process until request() is called or we
< grant the lock to another process in response to its request
< message.
```

<a id="sym-887747"></a>

## vrpn_PeerMutex::isHeldRemotely

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 215 · prototype

```
vrpn_bool vrpn_PeerMutex::isHeldRemotely(void) const
```

Комментарий исходника

```
< True from when RequestGranted callbacks are triggered until
< release() is called.
```

<a id="sym-887748"></a>

## vrpn_PeerMutex::numPeers

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 220 · prototype

```
int vrpn_PeerMutex::numPeers(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-887749"></a>

## vrpn_PeerMutex::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 224 · prototype

```
void vrpn_PeerMutex::mainloop(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887750"></a>

## vrpn_PeerMutex::request

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 226 · prototype

```
void vrpn_PeerMutex::request(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887751"></a>

## vrpn_PeerMutex::release

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 230 · prototype

```
void vrpn_PeerMutex::release(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887752"></a>

## vrpn_PeerMutex::addPeer

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 234 · prototype

```
void vrpn_PeerMutex::addPeer(const char * stationName)
```

Реализация для этой записи пока не установлена.

<a id="sym-887753"></a>

## vrpn_PeerMutex::addRequestGrantedCallback

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 237 · prototype

```
void vrpn_PeerMutex::addRequestGrantedCallback(void * userdata,int (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-887754"></a>

## vrpn_PeerMutex::addRequestDeniedCallback

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 239 · prototype

```
void vrpn_PeerMutex::addRequestDeniedCallback(void * userdata,int (*)(void *))
```

Комментарий исходника

```
< These callbacks are triggered when OUR request is granted.
```

<a id="sym-887755"></a>

## vrpn_PeerMutex::addTakeCallback

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 241 · prototype

```
void vrpn_PeerMutex::addTakeCallback(void * userdata,int (*)(void *))
```

Комментарий исходника

```
< These callbacks are triggered when OUR request is denied.
```

<a id="sym-887756"></a>

## vrpn_PeerMutex::addReleaseCallback

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 246 · prototype

```
void vrpn_PeerMutex::addReleaseCallback(void * userdata,int (*)(void *))
```

Комментарий исходника

```
< These callbacks are triggered when ANY peer gets the mutex.
< (If several peers are competing for the mutex, and the
<  implementation issues multiple "grants", these callbacks will
<  only be triggered once between triggerings of ReleaseCallbacks.)
```

<a id="sym-887757"></a>

## vrpn_PeerMutex::handle_request

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 282 · prototype

```
int VRPN_CALLBACK vrpn_PeerMutex::handle_request(void *,vrpn_HANDLERPARAM)
```

Реализация для этой записи пока не установлена.

<a id="sym-887758"></a>

## vrpn_PeerMutex::handle_release

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 283 · prototype

```
int VRPN_CALLBACK vrpn_PeerMutex::handle_release(void *,vrpn_HANDLERPARAM)
```

Реализация для этой записи пока не установлена.

<a id="sym-887759"></a>

## vrpn_PeerMutex::handle_grantRequest

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 284 · prototype

```
int VRPN_CALLBACK vrpn_PeerMutex::handle_grantRequest(void *,vrpn_HANDLERPARAM)
```

Реализация для этой записи пока не установлена.

<a id="sym-887760"></a>

## vrpn_PeerMutex::handle_denyRequest

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 285 · prototype

```
int VRPN_CALLBACK vrpn_PeerMutex::handle_denyRequest(void *,vrpn_HANDLERPARAM)
```

Реализация для этой записи пока не установлена.

<a id="sym-887761"></a>

## vrpn_PeerMutex::handle_losePeer

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 287 · prototype

```
int VRPN_CALLBACK vrpn_PeerMutex::handle_losePeer(void *,vrpn_HANDLERPARAM)
```

Реализация для этой записи пока не установлена.

<a id="sym-887762"></a>

## vrpn_PeerMutex::sendRequest

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 289 · prototype

```
void vrpn_PeerMutex::sendRequest(vrpn_Connection *)
```

Реализация для этой записи пока не установлена.

<a id="sym-887763"></a>

## vrpn_PeerMutex::sendRelease

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 290 · prototype

```
void vrpn_PeerMutex::sendRelease(vrpn_Connection *)
```

Реализация для этой записи пока не установлена.

<a id="sym-887764"></a>

## vrpn_PeerMutex::sendGrantRequest

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 291 · prototype

```
void vrpn_PeerMutex::sendGrantRequest(vrpn_Connection *,vrpn_uint32 IPnumber,vrpn_uint32 PortNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-887765"></a>

## vrpn_PeerMutex::sendDenyRequest

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 293 · prototype

```
void vrpn_PeerMutex::sendDenyRequest(vrpn_Connection *,vrpn_uint32 IPnumber,vrpn_uint32 PortNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-887766"></a>

## vrpn_PeerMutex::triggerGrantCallbacks

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 296 · prototype

```
void vrpn_PeerMutex::triggerGrantCallbacks(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887767"></a>

## vrpn_PeerMutex::triggerDenyCallbacks

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 297 · prototype

```
void vrpn_PeerMutex::triggerDenyCallbacks(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887768"></a>

## vrpn_PeerMutex::triggerTakeCallbacks

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 298 · prototype

```
void vrpn_PeerMutex::triggerTakeCallbacks(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887769"></a>

## vrpn_PeerMutex::triggerReleaseCallbacks

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 299 · prototype

```
void vrpn_PeerMutex::triggerReleaseCallbacks(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887770"></a>

## vrpn_PeerMutex::checkGrantMutex

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 301 · prototype

```
void vrpn_PeerMutex::checkGrantMutex(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887771"></a>

## vrpn_PeerMutex::init

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 303 · prototype

```
void vrpn_PeerMutex::init(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-887772"></a>

## vrpn_PeerMutex::vrpn_PeerMutex

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Mutex.h, строка 327 · prototype

```
vrpn_PeerMutex::vrpn_PeerMutex(const char * name,vrpn_Connection * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-887773"></a>

## vrpn_Poser::vrpn_Poser

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Poser.h, строка 20 · prototype

```
vrpn_Poser::vrpn_Poser(const char * name,vrpn_Connection * c=NULL)
```

Вхождение вызова · строки 20–20

```
20 В теле другой функции вызывается vrpn_Poser(const char* name, vrpn_Connection* c = NULL). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887774"></a>

## vrpn_Poser::~vrpn_Poser

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Poser.h, строка 22 · prototype

```
vrpn_Poser::~vrpn_Poser(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887775"></a>

## vrpn_Poser::p_print

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Poser.h, строка 24 · prototype

```
void vrpn_Poser::p_print()
```

Реализация для этой записи пока не установлена.

<a id="sym-887776"></a>

## vrpn_Poser::p_print_vel

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Poser.h, строка 25 · prototype

```
void vrpn_Poser::p_print_vel()
```

Реализация для этой записи пока не установлена.

<a id="sym-887777"></a>

## vrpn_Poser::register_types

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Poser.h, строка 50 · prototype

```
int vrpn_Poser::register_types(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887778"></a>

## vrpn_Poser::encode_to

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Poser.h, строка 52 · prototype

```
int vrpn_Poser::encode_to(char * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-887779"></a>

## vrpn_Poser::encode_vel_to

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Poser.h, строка 53 · prototype

```
int vrpn_Poser::encode_vel_to(char * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-887780"></a>

## vrpn_Poser::set_pose

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Poser.h, строка 55 · prototype

```
void vrpn_Poser::set_pose(const struct timeval t,const vrpn_float64 position[3],const vrpn_float64 quaternion[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-887781"></a>

## vrpn_Poser::set_pose_relative

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Poser.h, строка 58 · prototype

```
void vrpn_Poser::set_pose_relative(const struct timeval t,const vrpn_float64 position_delta[3],const vrpn_float64 quaternion[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-887782"></a>

## vrpn_Poser::set_pose_velocity

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Poser.h, строка 64 · prototype

```
void vrpn_Poser::set_pose_velocity(const struct timeval t,const vrpn_float64 position[3],const vrpn_float64 quaternion[4],const vrpn_float64 interval)
```

Реализация для этой записи пока не установлена.

<a id="sym-887783"></a>

## vrpn_Poser::set_pose_velocity_relative

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Poser.h, строка 68 · prototype

```
void vrpn_Poser::set_pose_velocity_relative(const struct timeval t,const vrpn_float64 velocity_delta[3],const vrpn_float64 quaternion[4],const vrpn_float64 interval_delta)
```

Реализация для этой записи пока не установлена.

<a id="sym-887784"></a>

## vrpn_Poser_Server::vrpn_Poser_Server

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Poser.h, строка 104 · prototype

```
vrpn_Poser_Server::vrpn_Poser_Server(const char * name,vrpn_Connection * c)
```

Вхождение вызова · строки 104–104

```
104 В теле другой функции вызывается vrpn_Poser_Server(const char* name, vrpn_Connection* c). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887785"></a>

## vrpn_Poser_Server::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Poser.h, строка 107 · prototype

```
void vrpn_Poser_Server::mainloop()
```

Комментарий исходника

```
This function should be called each time through app mainloop.
```

<a id="sym-887786"></a>

## vrpn_Poser_Server::register_change_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Poser.h, строка 109 · function

```
int vrpn_Poser_Server::register_change_handler(void * userdata,vrpn_POSERHANDLER handler)
```

Возвращает результат d_callback_list.register_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает d_callback_list.register_handler(userdata, handler)
```

<a id="sym-887787"></a>

## vrpn_Poser_Server::unregister_change_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Poser.h, строка 113 · function

```
int vrpn_Poser_Server::unregister_change_handler(void * userdata,vrpn_POSERHANDLER handler)
```

Возвращает результат d_callback_list.unregister_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает d_callback_list.unregister_handler(userdata, handler)
```

<a id="sym-887788"></a>

## vrpn_Poser_Server::register_relative_change_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Poser.h, строка 118 · function

```
int vrpn_Poser_Server::register_relative_change_handler(void * userdata,vrpn_POSERHANDLER handler)
```

Возвращает результат d_relative_callback_list.register_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–122

```
121 Возвращает d_relative_callback_list.register_handler(userdata, handler)
```

<a id="sym-887789"></a>

## vrpn_Poser_Server::unregister_relative_change_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Poser.h, строка 123 · function

```
int vrpn_Poser_Server::unregister_relative_change_handler(void * userdata,vrpn_POSERHANDLER handler)
```

Возвращает результат d_relative_callback_list.unregister_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–127

```
126 Возвращает d_relative_callback_list.unregister_handler(userdata, handler)
```

<a id="sym-887790"></a>

## vrpn_Poser_Server::handle_change_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Poser.h, строка 131 · prototype

```
int VRPN_CALLBACK vrpn_Poser_Server::handle_change_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887791"></a>

## vrpn_Poser_Server::handle_relative_change_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Poser.h, строка 133 · prototype

```
int VRPN_CALLBACK vrpn_Poser_Server::handle_relative_change_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887792"></a>

## vrpn_Poser_Server::handle_vel_change_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Poser.h, строка 135 · prototype

```
int VRPN_CALLBACK vrpn_Poser_Server::handle_vel_change_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887793"></a>

## vrpn_Poser_Server::handle_relative_vel_change_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Poser.h, строка 137 · prototype

```
int VRPN_CALLBACK vrpn_Poser_Server::handle_relative_vel_change_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-887794"></a>

## vrpn_Poser_Remote::vrpn_Poser_Remote

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Poser.h, строка 155 · prototype

```
vrpn_Poser_Remote::vrpn_Poser_Remote(const char * name,vrpn_Connection * c=NULL)
```

Комментарий исходника

```
The name of the poser to connect to, including connection name,
for example "poser@magnesium.cs.unc.edu". If you already
have the connection open, you can specify it as the second parameter.
This allows both servers and clients in the same thread, for example.
If it is not specified, then the connection will be looked up based
on the name passed in.
```

<a id="sym-887795"></a>

## vrpn_Poser_Remote::~vrpn_Poser_Remote

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Poser.h, строка 158 · prototype

```
vrpn_Poser_Remote::~vrpn_Poser_Remote(void)
```

Комментарий исходника

```
unregister all of the handlers registered with the connection
```

<a id="sym-887796"></a>

## vrpn_Poser_Remote::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Poser.h, строка 161 · prototype

```
void vrpn_Poser_Remote::mainloop()
```

Комментарий исходника

```
This routine calls the mainloop of the connection it's on
```

<a id="sym-887797"></a>

## vrpn_Poser_Remote::request_pose

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Poser.h, строка 164 · prototype

```
int vrpn_Poser_Remote::request_pose(const struct timeval t,const vrpn_float64 position[3],const vrpn_float64 quaternion[4])
```

Комментарий исходника

```
Routines to set the state of the poser
```

<a id="sym-887798"></a>

## vrpn_Poser_Remote::request_pose_relative

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Poser.h, строка 166 · prototype

```
int vrpn_Poser_Remote::request_pose_relative(const struct timeval t,const vrpn_float64 position_delta[3],const vrpn_float64 quaternion[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-887799"></a>

## vrpn_Poser_Remote::request_pose_velocity

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Poser.h, строка 169 · prototype

```
int vrpn_Poser_Remote::request_pose_velocity(const struct timeval t,const vrpn_float64 velocity[3],const vrpn_float64 quaternion[4],const vrpn_float64 interval)
```

Реализация для этой записи пока не установлена.

<a id="sym-887800"></a>

## vrpn_Poser_Remote::request_pose_velocity_relative

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Poser.h, строка 173 · prototype

```
int vrpn_Poser_Remote::request_pose_velocity_relative(const struct timeval t,const vrpn_float64 velocity_delta[3],const vrpn_float64 quaternion[4],const vrpn_float64 interval_delta)
```

Реализация для этой записи пока не установлена.

<a id="sym-887801"></a>

## vrpn_Poser_Remote::client_send_pose

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Poser.h, строка 180 · prototype

```
int vrpn_Poser_Remote::client_send_pose()
```

Реализация для этой записи пока не установлена.

<a id="sym-887802"></a>

## vrpn_Poser_Remote::client_send_pose_relative

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Poser.h, строка 181 · prototype

```
int vrpn_Poser_Remote::client_send_pose_relative()
```

Реализация для этой записи пока не установлена.

<a id="sym-887803"></a>

## vrpn_Poser_Remote::client_send_pose_velocity

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Poser.h, строка 183 · prototype

```
int vrpn_Poser_Remote::client_send_pose_velocity()
```

Комментарий исходника

```
Called by request_pose_relative
```

<a id="sym-887804"></a>

## vrpn_Poser_Remote::client_send_pose_velocity_relative

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Poser.h, строка 186 · prototype

```
int vrpn_Poser_Remote::client_send_pose_velocity_relative()
```

Реализация для этой записи пока не установлена.

<a id="sym-887805"></a>

## vrpn_RedundantTransmission::vrpn_RedundantTransmission

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_RedundantTransmission.h, строка 23 · prototype

```
vrpn_RedundantTransmission::vrpn_RedundantTransmission(vrpn_Connection * c)
```

Вхождение вызова · строки 23–23

```
23 В теле другой функции вызывается vrpn_RedundantTransmission(vrpn_Connection *c). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887806"></a>

## vrpn_RedundantTransmission::~vrpn_RedundantTransmission

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_RedundantTransmission.h, строка 24 · prototype

```
vrpn_RedundantTransmission::~vrpn_RedundantTransmission(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887807"></a>

## vrpn_RedundantTransmission::defaultRetransmissions

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_RedundantTransmission.h, строка 28 · prototype

```
vrpn_uint32 vrpn_RedundantTransmission::defaultRetransmissions(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-887808"></a>

## vrpn_RedundantTransmission::defaultInterval

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_RedundantTransmission.h, строка 29 · prototype

```
timeval vrpn_RedundantTransmission::defaultInterval(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-887809"></a>

## vrpn_RedundantTransmission::isEnabled

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_RedundantTransmission.h, строка 30 · prototype

```
vrpn_bool vrpn_RedundantTransmission::isEnabled(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-887810"></a>

## vrpn_RedundantTransmission::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_RedundantTransmission.h, строка 34 · prototype

```
void vrpn_RedundantTransmission::mainloop(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887811"></a>

## vrpn_RedundantTransmission::enable

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_RedundantTransmission.h, строка 38 · prototype

```
void vrpn_RedundantTransmission::enable(vrpn_bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-887812"></a>

## vrpn_RedundantTransmission::setDefaults

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_RedundantTransmission.h, строка 40 · prototype

```
void vrpn_RedundantTransmission::setDefaults(vrpn_uint32 numRetransmissions,timeval transmissionInterval)
```

Реализация для этой записи пока не установлена.

<a id="sym-887813"></a>

## vrpn_RedundantTransmission::pack_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_RedundantTransmission.h, строка 44 · prototype

```
int vrpn_RedundantTransmission::pack_message(vrpn_uint32 len,timeval time,vrpn_uint32 type,vrpn_uint32 sender,const char * buffer,vrpn_uint32 class_of_service,vrpn_int32 numRetransmissions=-1,timeval * transmissionInterval=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-887814"></a>

## vrpn_RedundantController_Protocol::encode_set

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_RedundantTransmission.h, строка 80 · prototype

```
char * vrpn_RedundantController_Protocol::encode_set(int * len,vrpn_uint32 num,timeval interval)
```

Реализация для этой записи пока не установлена.

<a id="sym-887815"></a>

## vrpn_RedundantController_Protocol::decode_set

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_RedundantTransmission.h, строка 81 · prototype

```
void vrpn_RedundantController_Protocol::decode_set(const char ** buf,vrpn_uint32 * num,timeval * interval)
```

Реализация для этой записи пока не установлена.

<a id="sym-887816"></a>

## vrpn_RedundantController_Protocol::encode_enable

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_RedundantTransmission.h, строка 83 · prototype

```
char * vrpn_RedundantController_Protocol::encode_enable(int * len,vrpn_bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-887817"></a>

## vrpn_RedundantController_Protocol::decode_enable

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_RedundantTransmission.h, строка 84 · prototype

```
void vrpn_RedundantController_Protocol::decode_enable(const char ** buf,vrpn_bool *)
```

Реализация для этой записи пока не установлена.

<a id="sym-887818"></a>

## vrpn_RedundantController_Protocol::register_types

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_RedundantTransmission.h, строка 86 · prototype

```
void vrpn_RedundantController_Protocol::register_types(vrpn_Connection *)
```

Реализация для этой записи пока не установлена.

<a id="sym-887819"></a>

## vrpn_RedundantController::vrpn_RedundantController

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_RedundantTransmission.h, строка 99 · prototype

```
vrpn_RedundantController::vrpn_RedundantController(vrpn_RedundantTransmission *,vrpn_Connection *)
```

Вхождение вызова · строки 99–99

```
99 В теле другой функции вызывается vrpn_RedundantController(vrpn_RedundantTransmission *, vrpn_Connection *). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887820"></a>

## vrpn_RedundantController::~vrpn_RedundantController

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_RedundantTransmission.h, строка 100 · prototype

```
vrpn_RedundantController::~vrpn_RedundantController(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887821"></a>

## vrpn_RedundantController::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_RedundantTransmission.h, строка 102 · prototype

```
void vrpn_RedundantController::mainloop(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887822"></a>

## vrpn_RedundantController::register_types

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_RedundantTransmission.h, строка 106 · prototype

```
int vrpn_RedundantController::register_types(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887823"></a>

## vrpn_RedundantController::handle_set

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_RedundantTransmission.h, строка 110 · prototype

```
int VRPN_CALLBACK vrpn_RedundantController::handle_set(void *,vrpn_HANDLERPARAM)
```

Реализация для этой записи пока не установлена.

<a id="sym-887824"></a>

## vrpn_RedundantController::handle_enable

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_RedundantTransmission.h, строка 111 · prototype

```
int VRPN_CALLBACK vrpn_RedundantController::handle_enable(void *,vrpn_HANDLERPARAM)
```

Реализация для этой записи пока не установлена.

<a id="sym-887825"></a>

## vrpn_RedundantRemote::vrpn_RedundantRemote

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_RedundantTransmission.h, строка 123 · prototype

```
vrpn_RedundantRemote::vrpn_RedundantRemote(vrpn_Connection *)
```

Вхождение вызова · строки 123–123

```
123 В теле другой функции вызывается vrpn_RedundantRemote(vrpn_Connection *). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887826"></a>

## vrpn_RedundantRemote::~vrpn_RedundantRemote

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_RedundantTransmission.h, строка 124 · prototype

```
vrpn_RedundantRemote::~vrpn_RedundantRemote(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887827"></a>

## vrpn_RedundantRemote::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_RedundantTransmission.h, строка 126 · prototype

```
void vrpn_RedundantRemote::mainloop(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887828"></a>

## vrpn_RedundantRemote::set

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_RedundantTransmission.h, строка 129 · prototype

```
void vrpn_RedundantRemote::set(int numRetransmissions,timeval transmissionInterval)
```

Реализация для этой записи пока не установлена.

<a id="sym-887829"></a>

## vrpn_RedundantRemote::enable

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_RedundantTransmission.h, строка 130 · prototype

```
void vrpn_RedundantRemote::enable(vrpn_bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-887830"></a>

## vrpn_RedundantRemote::register_types

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_RedundantTransmission.h, строка 133 · prototype

```
int vrpn_RedundantRemote::register_types(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887831"></a>

## vrpn_RedundantReceiver::vrpn_RedundantReceiver

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_RedundantTransmission.h, строка 160 · prototype

```
vrpn_RedundantReceiver::vrpn_RedundantReceiver(vrpn_Connection *)
```

Вхождение вызова · строки 160–160

```
160 В теле другой функции вызывается vrpn_RedundantReceiver(vrpn_Connection *). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887832"></a>

## vrpn_RedundantReceiver::~vrpn_RedundantReceiver

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_RedundantTransmission.h, строка 161 · prototype

```
vrpn_RedundantReceiver::~vrpn_RedundantReceiver(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887833"></a>

## vrpn_RedundantReceiver::register_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_RedundantTransmission.h, строка 163 · prototype

```
int vrpn_RedundantReceiver::register_handler(vrpn_int32 type,vrpn_MESSAGEHANDLER handler,void * userdata,vrpn_int32 sender=vrpn_ANY_SENDER)
```

Реализация для этой записи пока не установлена.

<a id="sym-887834"></a>

## vrpn_RedundantReceiver::unregister_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_RedundantTransmission.h, строка 166 · prototype

```
int vrpn_RedundantReceiver::unregister_handler(vrpn_int32 type,vrpn_MESSAGEHANDLER handler,void * userdata,vrpn_int32 sender=vrpn_ANY_SENDER)
```

Реализация для этой записи пока не установлена.

<a id="sym-887835"></a>

## vrpn_RedundantReceiver::record

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_RedundantTransmission.h, строка 170 · prototype

```
void vrpn_RedundantReceiver::record(vrpn_bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-887836"></a>

## vrpn_RedundantReceiver::writeMemory

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_RedundantTransmission.h, строка 174 · prototype

```
void vrpn_RedundantReceiver::writeMemory(const char * filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-887837"></a>

## vrpn_RedundantReceiver::clearMemory

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_RedundantTransmission.h, строка 180 · prototype

```
void vrpn_RedundantReceiver::clearMemory(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887838"></a>

## vrpn_RedundantReceiver::RRRecord::RRRecord

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_RedundantTransmission.h, строка 187 · prototype

```
vrpn_RedundantReceiver::RRRecord::RRRecord(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887839"></a>

## vrpn_RedundantReceiver::handle_possiblyRedundantMessage

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_RedundantTransmission.h, строка 211 · prototype

```
int VRPN_CALLBACK vrpn_RedundantReceiver::handle_possiblyRedundantMessage(void *,vrpn_HANDLERPARAM)
```

Реализация для этой записи пока не установлена.

<a id="sym-887840"></a>

## vrpn_open_commport

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Serial.h, строка 32 · prototype

```
VRPN_API int vrpn_open_commport(const char * portname,long baud,int charsize=8,vrpn_SER_PARITY parity=vrpn_SER_PARITY_NONE,bool rts_flow=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-887841"></a>

## vrpn_set_rts

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Serial.h, строка 42 · prototype

```
VRPN_API int vrpn_set_rts(int comm)
```

Комментарий исходника

```
@name RTS Hardware Flow Control
Set and clear functions for the RTS ("ready to send") hardware flow-
control bit.  These are used on a port that is already open.  Some
devices (like the Ascension Flock of Birds) use this to reset the
device.  Return 0 on success, nonzero on error.
@{
```

<a id="sym-887842"></a>

## vrpn_clear_rts

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Serial.h, строка 43 · prototype

```
VRPN_API int vrpn_clear_rts(int comm)
```

Реализация для этой записи пока не установлена.

<a id="sym-887843"></a>

## vrpn_close_commport

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Serial.h, строка 46 · prototype

```
VRPN_API int vrpn_close_commport(int comm)
```

Реализация для этой записи пока не установлена.

<a id="sym-887844"></a>

## vrpn_flush_input_buffer

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Serial.h, строка 50 · prototype

```
VRPN_API int vrpn_flush_input_buffer(int comm)
```

Комментарий исходника

```
@brief Throw out any characters within the input buffer.
@returns 0 on success, -1 on error.
```

<a id="sym-887845"></a>

## vrpn_flush_output_buffer

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Serial.h, строка 54 · prototype

```
VRPN_API int vrpn_flush_output_buffer(int comm)
```

Комментарий исходника

```
@brief Throw out any characters (do not send) within the output buffer
@returns 0 on success, tc err codes (whatever those are) on error.
```

<a id="sym-887846"></a>

## vrpn_drain_output_buffer

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Serial.h, строка 60 · prototype

```
VRPN_API int vrpn_drain_output_buffer(int comm)
```

Комментарий исходника

```
@brief Wait until all of the characters in the output buffer are sent, then
return.

@returns 0 on success, -1 on error.
```

<a id="sym-887847"></a>

## vrpn_read_available_characters

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Serial.h, строка 71 · prototype

```
VRPN_API int vrpn_read_available_characters(int comm,unsigned char * buffer,size_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-887848"></a>

## vrpn_read_available_characters

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Serial.h, строка 72 · prototype

```
VRPN_API int vrpn_read_available_characters(int comm,unsigned char * buffer,size_t count,struct timeval * timeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-887849"></a>

## vrpn_write_characters

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Serial.h, строка 86 · prototype

```
VRPN_API int vrpn_write_characters(int comm,const unsigned char * buffer,size_t bytes)
```

Комментарий исходника

```
@name Write routines

Write the specified number of characters.  Some devices can't accept writes
that
are too fast, so need time between characters; the write_slowly function
handles
this case.
@}
```

<a id="sym-887850"></a>

## vrpn_write_slowly

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Serial.h, строка 88 · prototype

```
VRPN_API int vrpn_write_slowly(int comm,const unsigned char * buffer,size_t bytes,int millisec_delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-887851"></a>

## vrpn_SerialPort::vrpn_SerialPort

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SerialPort.h, строка 40 · prototype

```
vrpn_SerialPort::vrpn_SerialPort(const char * portname,long baud,int charsize=8,vrpn_SER_PARITY parity=vrpn_SER_PARITY_NONE)
```

Комментарий исходника

```
@brief Construct and open port
@sa vrpn_open_commport
@throws OpenFailure
```

<a id="sym-887852"></a>

## vrpn_SerialPort::vrpn_SerialPort

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SerialPort.h, строка 44 · prototype

```
vrpn_SerialPort::vrpn_SerialPort()
```

Комментарий исходника

```
@brief Construct without opening
```

<a id="sym-887853"></a>

## vrpn_SerialPort::~vrpn_SerialPort

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SerialPort.h, строка 47 · prototype

```
vrpn_SerialPort::~vrpn_SerialPort()
```

Комментарий исходника

```
@brief Destructor - closes port if open.
```

<a id="sym-887854"></a>

## vrpn_SerialPort::open

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SerialPort.h, строка 54 · prototype

```
void vrpn_SerialPort::open(const char * portname,long baud,int charsize=8,vrpn_SER_PARITY parity=vrpn_SER_PARITY_NONE)
```

Комментарий исходника

```
@name Open/Close Methods
@{
@brief Open serial port
@sa vrpn_open_commport
@throws OpenFailure, AlreadyOpen
```

<a id="sym-887855"></a>

## vrpn_SerialPort::is_open

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SerialPort.h, строка 56 · prototype

```
bool vrpn_SerialPort::is_open() const
```

[Разбор связанной реализации](symbols-0888.md#sym-887881)

<a id="sym-887856"></a>

## vrpn_SerialPort::close

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SerialPort.h, строка 60 · prototype

```
void vrpn_SerialPort::close()
```

Комментарий исходника

```
@brief Close the serial port.
@throws NotOpen, CloseFailure
```

<a id="sym-887857"></a>

## vrpn_SerialPort::write

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SerialPort.h, строка 67 · prototype

```
int vrpn_SerialPort::write(std::string const & buffer)
```

Комментарий исходника

```
@name Write
@returns number of bytes written
@throws WriteFailure, NotOpen
@{
```

<a id="sym-887858"></a>

## vrpn_SerialPort::write

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SerialPort.h, строка 68 · prototype

```
int vrpn_SerialPort::write(const unsigned char * buffer,int bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-887859"></a>

## vrpn_SerialPort::read_available_characters

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SerialPort.h, строка 76 · prototype

```
int vrpn_SerialPort::read_available_characters(unsigned char * buffer,int count)
```

Комментарий исходника

```
@name Read
@throws ReadFailure, NotOpen
@{
@brief Read available characters from input buffer, up to indicated
count.
```

<a id="sym-887860"></a>

## vrpn_SerialPort::read_available_characters

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SerialPort.h, строка 80 · prototype

```
std::string vrpn_SerialPort::read_available_characters(int count=-1)
```

Комментарий исходника

```
@brief Read available characters from input buffer, up to indicated
count (or -1 for no limit)
```

<a id="sym-887861"></a>

## vrpn_SerialPort::read_available_characters

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SerialPort.h, строка 84 · prototype

```
int vrpn_SerialPort::read_available_characters(unsigned char * buffer,int count,struct timeval & timeout)
```

Комментарий исходника

```
@brief Read available characters from input buffer, and wait up to the
indicated timeout for those remaining, up to indicated count.
```

<a id="sym-887862"></a>

## vrpn_SerialPort::read_available_characters

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SerialPort.h, строка 89 · prototype

```
std::string vrpn_SerialPort::read_available_characters(int count,struct timeval & timeout)
```

Комментарий исходника

```
@brief Read available characters from input buffer, and wait up to the
indicated timeout for those remaining, up to indicated count.
```

<a id="sym-887863"></a>

## vrpn_SerialPort::flush_input_buffer

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SerialPort.h, строка 97 · prototype

```
void vrpn_SerialPort::flush_input_buffer()
```

Комментарий исходника

```
@brief Throw out any characters within the input buffer.
@throws FlushFailure, NotOpen
```

<a id="sym-887864"></a>

## vrpn_SerialPort::flush_output_buffer

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SerialPort.h, строка 101 · prototype

```
void vrpn_SerialPort::flush_output_buffer()
```

Комментарий исходника

```
@brief Throw out any characters (do not send) within the output buffer.
@throws FlushFailure, NotOpen
```

<a id="sym-887865"></a>

## vrpn_SerialPort::drain_output_buffer

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SerialPort.h, строка 105 · prototype

```
void vrpn_SerialPort::drain_output_buffer()
```

Комментарий исходника

```
@brief Wait until all of the characters in the output buffer are sent,
then return.
```

<a id="sym-887866"></a>

## vrpn_SerialPort::set_rts

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SerialPort.h, строка 116 · prototype

```
void vrpn_SerialPort::set_rts()
```

Комментарий исходника

```
@name RTS
@brief Set and clear functions for the RTS ("ready to send") hardware
flow- control bit.

These are used on a port that is already open. Some devices (like the
Ascension Flock of Birds) use this to reset the device.
@throws RTSFailure, NotOpen
@{
```

<a id="sym-887867"></a>

## vrpn_SerialPort::clear_rts

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SerialPort.h, строка 117 · prototype

```
void vrpn_SerialPort::clear_rts()
```

Реализация для этой записи пока не установлена.

<a id="sym-887868"></a>

## vrpn_SerialPort::assign_rts

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SerialPort.h, строка 118 · prototype

```
void vrpn_SerialPort::assign_rts(bool set)
```

[Разбор связанной реализации](symbols-0888.md#sym-887882)

<a id="sym-887869"></a>

## vrpn_SerialPort::requiresOpen

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SerialPort.h, строка 135 · prototype

```
void vrpn_SerialPort::requiresOpen() const
```

[Разбор связанной реализации](symbols-0888.md#sym-887883)

<a id="sym-887870"></a>

## vrpn_SerialPort::vrpn_SerialPort

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SerialPort.h, строка 138 · prototype

```
vrpn_SerialPort::vrpn_SerialPort(vrpn_SerialPort const &)
```

Комментарий исходника

```
@name Non-copyable
@{
```

<a id="sym-887871"></a>

## vrpn_SerialPort::operator =

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SerialPort.h, строка 139 · prototype

```
vrpn_SerialPort const & vrpn_SerialPort::operator =(vrpn_SerialPort const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-887872"></a>

## vrpn_SerialPort::AlreadyOpen::AlreadyOpen

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SerialPort.h, строка 146 · function

```
vrpn_SerialPort::AlreadyOpen::AlreadyOpen()
```

AST · строки 146–149

```
147 Инициализирует — : std::logic_error("Tried to open a serial port that was already open.")
148 Пустое тело функции.
```

<a id="sym-887873"></a>

## vrpn_SerialPort::NotOpen::NotOpen

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SerialPort.h, строка 153 · function

```
vrpn_SerialPort::NotOpen::NotOpen()
```

AST · строки 153–156

```
154 Инициализирует — : std::logic_error("Tried to use a serial port that was not yet open.")
155 Пустое тело функции.
```

<a id="sym-887874"></a>

## vrpn_SerialPort::OpenFailure::OpenFailure

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SerialPort.h, строка 160 · function

```
vrpn_SerialPort::OpenFailure::OpenFailure()
```

AST · строки 160–164

```
161 Инициализирует — : std::runtime_error( "Received an error when trying to open serial port.")
163 Пустое тело функции.
```

<a id="sym-887875"></a>

## vrpn_SerialPort::CloseFailure::CloseFailure

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SerialPort.h, строка 168 · function

```
vrpn_SerialPort::CloseFailure::CloseFailure()
```

AST · строки 168–172

```
169 Инициализирует — : std::runtime_error( "Received an error when trying to close serial port.")
171 Пустое тело функции.
```

<a id="sym-887876"></a>

## vrpn_SerialPort::RTSFailure::RTSFailure

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SerialPort.h, строка 176 · function

```
vrpn_SerialPort::RTSFailure::RTSFailure()
```

AST · строки 176–179

```
177 Инициализирует — : std::runtime_error("Failed to modify serial port RTS status.")
178 Пустое тело функции.
```

<a id="sym-887877"></a>

## vrpn_SerialPort::ReadFailure::ReadFailure

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SerialPort.h, строка 183 · function

```
vrpn_SerialPort::ReadFailure::ReadFailure()
```

AST · строки 183–186

```
184 Инициализирует — : std::runtime_error("Failure on serial port read.")
185 Пустое тело функции.
```

<a id="sym-887878"></a>

## vrpn_SerialPort::WriteFailure::WriteFailure

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SerialPort.h, строка 190 · function

```
vrpn_SerialPort::WriteFailure::WriteFailure()
```

AST · строки 190–193

```
191 Инициализирует — : std::runtime_error("Failure on serial port write.")
192 Пустое тело функции.
```

<a id="sym-887879"></a>

## vrpn_SerialPort::FlushFailure::FlushFailure

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SerialPort.h, строка 197 · function

```
vrpn_SerialPort::FlushFailure::FlushFailure()
```

AST · строки 197–200

```
198 Инициализирует — : std::runtime_error("Failure on serial port flush.")
199 Пустое тело функции.
```

<a id="sym-887880"></a>

## vrpn_SerialPort::DrainFailure::DrainFailure

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SerialPort.h, строка 204 · function

```
vrpn_SerialPort::DrainFailure::DrainFailure()
```

AST · строки 204–207

```
205 Инициализирует — : std::runtime_error("Failure on serial port drain.")
206 Пустое тело функции.
```

<a id="sym-887881"></a>

## vrpn_SerialPort::is_open

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SerialPort.h, строка 210 · function

```
bool vrpn_SerialPort::is_open() const
```

Результат определяет оператор != для левого операнда _comm и правого операнда -1.

AST · строки 210–210

```
210 Возвращает _comm != -1
```

<a id="sym-887882"></a>

## vrpn_SerialPort::assign_rts

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SerialPort.h, строка 212 · function

```
void vrpn_SerialPort::assign_rts(bool set)
```

AST · строки 212–220

```
214 Если (set)
215   Вызывает set_rts()
217 Иначе
218   Вызывает clear_rts()
```

<a id="sym-887883"></a>

## vrpn_SerialPort::requiresOpen

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SerialPort.h, строка 222 · function

```
void vrpn_SerialPort::requiresOpen() const
```

AST · строки 222–227

```
224 Если (!is_open())
225   Выбрасывает исключение — throw NotOpen();
```

<a id="sym-887884"></a>

## vrpn_gettimeofday

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Shared.h, строка 123 · prototype

```
VRPN_API int vrpn_gettimeofday(struct timeval * tp,void * tzp=NULL)
```

Комментарий исходника

```
Whether or not we export gettimeofday, we declare the
vrpn_gettimeofday() function on Windows.
```

<a id="sym-887885"></a>

## vrpn_TimevalNormalize

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Shared.h, строка 153 · prototype

```
VRPN_API struct timeval vrpn_TimevalNormalize(const struct timeval & tv)
```

Комментарий исходника

```
make sure tv_usec is less than 1,000,000
```

<a id="sym-887886"></a>

## vrpn_TimevalSum

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Shared.h, строка 155 · prototype

```
VRPN_API struct timeval vrpn_TimevalSum(const struct timeval & tv1,const struct timeval & tv2)
```

Реализация для этой записи пока не установлена.

<a id="sym-887887"></a>

## vrpn_TimevalDiff

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Shared.h, строка 157 · prototype

```
VRPN_API struct timeval vrpn_TimevalDiff(const struct timeval & tv1,const struct timeval & tv2)
```

Реализация для этой записи пока не установлена.

<a id="sym-887888"></a>

## vrpn_TimevalScale

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Shared.h, строка 159 · prototype

```
VRPN_API struct timeval vrpn_TimevalScale(const struct timeval & tv,double scale)
```

Реализация для этой записи пока не установлена.

<a id="sym-887889"></a>

## vrpn_TimevalDuration

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Shared.h, строка 163 · prototype

```
VRPN_API unsigned long vrpn_TimevalDuration(struct timeval endT,struct timeval startT)
```

Комментарий исходника

```
@brief Return number of microseconds between startT and endT.
```

<a id="sym-887890"></a>

## vrpn_TimevalDurationSeconds

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Shared.h, строка 168 · prototype

```
VRPN_API double vrpn_TimevalDurationSeconds(struct timeval endT,struct timeval startT)
```

Комментарий исходника

```
@brief Return the number of seconds between startT and endT as a
floating-point value.
```

<a id="sym-887891"></a>

## vrpn_TimevalGreater

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Shared.h, строка 171 · prototype

```
VRPN_API bool vrpn_TimevalGreater(const struct timeval & tv1,const struct timeval & tv2)
```

Реализация для этой записи пока не установлена.

<a id="sym-887892"></a>

## vrpn_TimevalEqual

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Shared.h, строка 173 · prototype

```
VRPN_API bool vrpn_TimevalEqual(const struct timeval & tv1,const struct timeval & tv2)
```

Реализация для этой записи пока не установлена.

<a id="sym-887893"></a>

## vrpn_TimevalMsecs

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Shared.h, строка 176 · prototype

```
VRPN_API double vrpn_TimevalMsecs(const struct timeval & tv1)
```

Реализация для этой записи пока не установлена.

<a id="sym-887894"></a>

## vrpn_MsecsTimeval

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Shared.h, строка 178 · prototype

```
VRPN_API struct timeval vrpn_MsecsTimeval(const double dMsecs)
```

Реализация для этой записи пока не установлена.

<a id="sym-887895"></a>

## vrpn_SleepMsecs

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Shared.h, строка 179 · prototype

```
VRPN_API void vrpn_SleepMsecs(double dMilliSecs)
```

Реализация для этой записи пока не установлена.

<a id="sym-887896"></a>

## vrpn_htond

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Shared.h, строка 186 · prototype

```
VRPN_API vrpn_float64 vrpn_htond(vrpn_float64 d)
```

Комментарий исходника

```
xform a double to/from network order -- like htonl and htons
```

<a id="sym-887897"></a>

## vrpn_ntohd

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Shared.h, строка 187 · prototype

```
VRPN_API vrpn_float64 vrpn_ntohd(vrpn_float64 d)
```

Реализация для этой записи пока не установлена.

<a id="sym-887898"></a>

## vrpn_buffer

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Shared.h, строка 203 · prototype

```
VRPN_API int vrpn_buffer(char ** insertPt,vrpn_int32 * buflen,const char * string,vrpn_int32 length)
```

Комментарий исходника

```
Read and write strings (not single items).
```

<a id="sym-887899"></a>

## vrpn_unbuffer

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Shared.h, строка 205 · prototype

```
VRPN_API int vrpn_unbuffer(const char ** buffer,char * string,vrpn_int32 length)
```

Реализация для этой записи пока не установлена.

<a id="sym-887900"></a>

## vrpn_unbuffer

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Shared.h, строка 209 · prototype

```
VRPN_API int vrpn_unbuffer(const char ** buffer,timeval * t)
```

Комментарий исходника

```
Read and write timeval.
```

<a id="sym-887901"></a>

## vrpn_buffer

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Shared.h, строка 210 · prototype

```
VRPN_API int vrpn_buffer(char ** insertPt,vrpn_int32 * buflen,const timeval t)
```

Реализация для этой записи пока не установлена.

<a id="sym-887902"></a>

## vrpn_byte_order::hton

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Shared.h, строка 262 · function

```
vrpn_uint8 vrpn_byte_order::hton(vrpn_uint8 hostval)
```

AST · строки 262–262

```
262 Возвращает hostval
```

<a id="sym-887903"></a>

## vrpn_byte_order::ntoh

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Shared.h, строка 265 · function

```
vrpn_uint8 vrpn_byte_order::ntoh(vrpn_uint8 netval)
```

AST · строки 265–265

```
265 Возвращает netval
```

<a id="sym-887904"></a>

## vrpn_byte_order::hton

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Shared.h, строка 268 · function

```
vrpn_uint16 vrpn_byte_order::hton(vrpn_uint16 hostval)
```

Возвращает результат htons с аргументами hostval. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–268

```
268 Возвращает htons(hostval)
```

<a id="sym-887905"></a>

## vrpn_byte_order::ntoh

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Shared.h, строка 271 · function

```
vrpn_uint16 vrpn_byte_order::ntoh(vrpn_uint16 netval)
```

Возвращает результат ntohs с аргументами netval. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–271

```
271 Возвращает ntohs(netval)
```

<a id="sym-887906"></a>

## vrpn_byte_order::hton

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Shared.h, строка 274 · function

```
vrpn_uint32 vrpn_byte_order::hton(vrpn_uint32 hostval)
```

Возвращает результат htonl с аргументами hostval. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–274

```
274 Возвращает htonl(hostval)
```

<a id="sym-887907"></a>

## vrpn_byte_order::ntoh

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Shared.h, строка 277 · function

```
vrpn_uint32 vrpn_byte_order::ntoh(vrpn_uint32 netval)
```

Возвращает результат ntohl с аргументами netval. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–277

```
277 Возвращает ntohl(netval)
```

<a id="sym-887908"></a>

## vrpn_byte_order::hton

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Shared.h, строка 280 · function

```
vrpn_float64 vrpn_byte_order::hton(vrpn_float64 hostval)
```

Возвращает результат vrpn_htond с аргументами hostval. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–280

```
280 Возвращает vrpn_htond(hostval)
```

<a id="sym-887909"></a>

## vrpn_byte_order::ntoh

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Shared.h, строка 283 · function

```
vrpn_float64 vrpn_byte_order::ntoh(vrpn_float64 netval)
```

Возвращает результат vrpn_ntohd с аргументами netval. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–283

```
283 Возвращает vrpn_ntohd(netval)
```

<a id="sym-887910"></a>

## vrpn_byte_order::hton

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Shared.h, строка 287 · function

```
T vrpn_byte_order::hton(T input)
```

AST · строки 287–296

```
289 Объявляет — union { T asInput; typename vrpn_detail::uint_traits<sizeof(T)>::type asInt; } inVal, outVal;
293 Записывает в inVal.asInput значение input
294 Записывает в outVal.asInt значение hton(inVal.asInt)
295 Возвращает outVal.asInput
```

<a id="sym-887911"></a>

## vrpn_byte_order::ntoh

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Shared.h, строка 300 · function

```
T vrpn_byte_order::ntoh(T input)
```

AST · строки 300–309

```
302 Объявляет — union { T asInput; typename vrpn_detail::uint_traits<sizeof(T)>::type asInt; } inVal, outVal;
306 Записывает в inVal.asInput значение input
307 Записывает в outVal.asInt значение ntoh(inVal.asInt)
308 Возвращает outVal.asInput
```

<a id="sym-887912"></a>

## vrpn_unbuffer_from_little_endian

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Shared.h, строка 352 · function

```
T vrpn_unbuffer_from_little_endian(ByteT * & input)
```

AST · строки 352–374

```
354 Объявляет — using namespace vrpn_byte_order;
356 Вызывает VRPN_STATIC_ASSERT(sizeof(ByteT) == 1, SIZE_OF_BUFFER_ITEM_IS_NOT_ONE_BYTE)
359 Объявляет — union { typename ::vrpn_detail::remove_const<ByteT>::type bytes[sizeof(T)]; T typed; } value;
365 Цикл — for (unsigned int i = 0, j = sizeof(T) - 1; i < sizeof(T); ++i, --j)
366   Записывает в value.bytes[i] значение input[j]
370 Обновляет input операцией += с sizeof(T)
373 Возвращает ntoh(value.typed)
```

<a id="sym-887913"></a>

## vrpn_unbuffer

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Shared.h, строка 380 · function

```
T vrpn_unbuffer(ByteT * & input)
```

AST · строки 380–400

```
382 Объявляет — using namespace vrpn_byte_order;
384 Вызывает VRPN_STATIC_ASSERT(sizeof(ByteT) == 1, SIZE_OF_BUFFER_ITEM_IS_NOT_ONE_BYTE)
387 Объявляет — union { typename ::vrpn_detail::remove_const<ByteT>::type bytes[sizeof(T)]; T typed; } value;
393 Вызывает memcpy(value.bytes, input, sizeof(T))
396 Обновляет input операцией += с sizeof(T)
399 Возвращает ntoh(value.typed)
```

<a id="sym-887914"></a>

## vrpn_buffer_to_little_endian

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Shared.h, строка 407 · function

```
int vrpn_buffer_to_little_endian(ByteT ** insertPt,vrpn_int32 * buflen,const T inVal)
```

AST · строки 407–443

```
409 Объявляет — using namespace vrpn_byte_order;
411 Вызывает VRPN_STATIC_ASSERT(sizeof(ByteT) == 1, SIZE_OF_BUFFER_ITEM_IS_NOT_ONE_BYTE)
413 Если ((insertPt == NULL) || (buflen == NULL))
414   Вызывает fprintf(stderr, "vrpn_buffer: NULL pointer\n")
415   Возвращает -1
418 Если (sizeof(T) > static_cast<size_t>(*buflen))
419   Вызывает fprintf(stderr, "vrpn_buffer: buffer not large enough\n")
420   Возвращает -1
424 Объявляет — union { typename ::vrpn_detail::remove_const<ByteT>::type bytes[sizeof(T)]; T typed; } value;
430 Записывает в value.typed значение hton(inVal)
433 Цикл — for (unsigned int i = 0, j = sizeof(T) - 1; i < sizeof(T); ++i, --j)
434   Записывает в (*insertPt)[i] значение value.bytes[j]
438 Обновляет *insertPt операцией += с sizeof(T)
440 Обновляет *buflen операцией -= с sizeof(T)
442 Возвращает 0
```

<a id="sym-887915"></a>

## vrpn_buffer

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Shared.h, строка 450 · function

```
int vrpn_buffer(ByteT ** insertPt,vrpn_int32 * buflen,const T inVal)
```

AST · строки 450–484

```
452 Объявляет — using namespace vrpn_byte_order;
454 Вызывает VRPN_STATIC_ASSERT(sizeof(ByteT) == 1, SIZE_OF_BUFFER_ITEM_IS_NOT_ONE_BYTE)
456 Если ((insertPt == NULL) || (buflen == NULL))
457   Вызывает fprintf(stderr, "vrpn_buffer: NULL pointer\n")
458   Возвращает -1
461 Если (sizeof(T) > static_cast<size_t>(*buflen))
462   Вызывает fprintf(stderr, "vrpn_buffer: buffer not large enough\n")
463   Возвращает -1
467 Объявляет — union { typename ::vrpn_detail::remove_const<ByteT>::type bytes[sizeof(T)]; T typed; } value;
473 Записывает в value.typed значение hton(inVal)
476 Вызывает memcpy(*insertPt, value.bytes, sizeof(T))
479 Обновляет *insertPt операцией += с sizeof(T)
481 Обновляет *buflen операцией -= с sizeof(T)
483 Возвращает 0
```

<a id="sym-887916"></a>

## vrpn_unbuffer

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Shared.h, строка 487 · function

```
int vrpn_unbuffer(ByteT ** input,T * lvalue)
```

AST · строки 487–491

```
489 Записывает в *lvalue значение ::vrpn_unbuffer<T, ByteT>(*input)
490 Возвращает 0
```

<a id="sym-887917"></a>

## vrpn_test_pack_unpack

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Shared.h, строка 494 · prototype

```
bool vrpn_test_pack_unpack(void)
```

Комментарий исходника

```
Returns true if tests work and false if they do not.
```

<a id="sym-887918"></a>

## vrpn_SharedObject::vrpn_SharedObject

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 126 · prototype

```
vrpn_SharedObject::vrpn_SharedObject(const char * name,const char * tname,vrpn_int32 mode)
```

Вхождение вызова · строки 126–126

```
126 В теле другой функции вызывается vrpn_SharedObject(const char *name, const char *tname, vrpn_int32 mode). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887919"></a>

## vrpn_SharedObject::~vrpn_SharedObject

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 127 · prototype

```
vrpn_SharedObject::~vrpn_SharedObject(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887920"></a>

## vrpn_SharedObject::name

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 131 · prototype

```
const char * vrpn_SharedObject::name(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-887921"></a>

## vrpn_SharedObject::isSerializer

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 132 · prototype

```
vrpn_bool vrpn_SharedObject::isSerializer(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-887922"></a>

## vrpn_SharedObject::bindConnection

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 136 · prototype

```
void vrpn_SharedObject::bindConnection(vrpn_Connection *)
```

Реализация для этой записи пока не установлена.

<a id="sym-887923"></a>

## vrpn_SharedObject::useLamportClock

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 141 · prototype

```
void vrpn_SharedObject::useLamportClock(vrpn_LamportClock *)
```

Реализация для этой записи пока не установлена.

<a id="sym-887924"></a>

## vrpn_SharedObject::becomeSerializer

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 147 · prototype

```
void vrpn_SharedObject::becomeSerializer(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887925"></a>

## vrpn_SharedObject::registerDeferredUpdateCallback

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 156 · prototype

```
void vrpn_SharedObject::registerDeferredUpdateCallback(vrpnDeferredUpdateCallback,void * userdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-887926"></a>

## vrpn_SharedObject::shouldSendUpdate

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 199 · prototype

```
vrpn_bool vrpn_SharedObject::shouldSendUpdate(vrpn_bool isLocalSet,vrpn_bool acceptedUpdate)
```

Реализация для этой записи пока не установлена.

<a id="sym-887927"></a>

## vrpn_SharedObject::yankCallbacks

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 202 · prototype

```
int vrpn_SharedObject::yankCallbacks(vrpn_bool isLocal)
```

Реализация для этой записи пока не установлена.

<a id="sym-887928"></a>

## vrpn_SharedObject::handle_requestSerializer

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 206 · prototype

```
int VRPN_CALLBACK vrpn_SharedObject::handle_requestSerializer(void *,vrpn_HANDLERPARAM)
```

Реализация для этой записи пока не установлена.

<a id="sym-887929"></a>

## vrpn_SharedObject::handle_grantSerializer

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 207 · prototype

```
int VRPN_CALLBACK vrpn_SharedObject::handle_grantSerializer(void *,vrpn_HANDLERPARAM)
```

Реализация для этой записи пока не установлена.

<a id="sym-887930"></a>

## vrpn_SharedObject::handle_assumeSerializer

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 208 · prototype

```
int VRPN_CALLBACK vrpn_SharedObject::handle_assumeSerializer(void *,vrpn_HANDLERPARAM)
```

Реализация для этой записи пока не установлена.

<a id="sym-887931"></a>

## vrpn_SharedObject::yankDeferredUpdateCallbacks

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 225 · prototype

```
int vrpn_SharedObject::yankDeferredUpdateCallbacks(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887932"></a>

## vrpn_SharedObject::serverPostBindCleanup

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 228 · prototype

```
void vrpn_SharedObject::serverPostBindCleanup(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887933"></a>

## vrpn_SharedObject::remotePostBindCleanup

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 229 · prototype

```
void vrpn_SharedObject::remotePostBindCleanup(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887934"></a>

## vrpn_SharedObject::sendUpdate

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 231 · prototype

```
void vrpn_SharedObject::sendUpdate(void)
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-887935"></a>

## vrpn_SharedObject::handleUpdate

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 233 · prototype

```
int vrpn_SharedObject::handleUpdate(vrpn_HANDLERPARAM)
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-887936"></a>

## vrpn_SharedObject::handle_gotConnection

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 235 · prototype

```
int VRPN_CALLBACK vrpn_SharedObject::handle_gotConnection(void *,vrpn_HANDLERPARAM)
```

Реализация для этой записи пока не установлена.

<a id="sym-887937"></a>

## vrpn_SharedObject::handle_update

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 239 · prototype

```
int VRPN_CALLBACK vrpn_SharedObject::handle_update(void *,vrpn_HANDLERPARAM)
```

Комментарий исходника

```
< Register this handler in postBindCleanup();
< it calls sendUpdate() to make sure the remote has the
< correct value on first connection.
```

<a id="sym-887938"></a>

## vrpn_SharedObject::postBindCleanup

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 244 · prototype

```
void vrpn_SharedObject::postBindCleanup(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887939"></a>

## vrpn_Shared_int32::vrpn_Shared_int32

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 250 · prototype

```
vrpn_Shared_int32::vrpn_Shared_int32(const char * name,vrpn_int32 defaultValue=0,vrpn_int32 mode=VRPN_SO_DEFAULT)
```

Вхождение вызова · строки 250–251

```
250 В теле другой функции вызывается vrpn_Shared_int32(const char *name, vrpn_int32 defaultValue = 0, vrpn_int32 mode = VRPN_SO_DEFAULT). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887940"></a>

## vrpn_Shared_int32::~vrpn_Shared_int32

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 252 · prototype

```
vrpn_Shared_int32::~vrpn_Shared_int32(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887941"></a>

## vrpn_Shared_int32::value

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 256 · prototype

```
vrpn_int32 vrpn_Shared_int32::value(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-887942"></a>

## vrpn_Shared_int32::operator vrpn_int32

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 257 · prototype

```
vrpn_Shared_int32::operator vrpn_int32() const
```

Реализация для этой записи пока не установлена.

<a id="sym-887943"></a>

## vrpn_Shared_int32::operator =

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 261 · prototype

```
vrpn_Shared_int32 & vrpn_Shared_int32::operator =(vrpn_int32 newValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-887944"></a>

## vrpn_Shared_int32::set

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 264 · prototype

```
vrpn_Shared_int32 & vrpn_Shared_int32::set(vrpn_int32 newValue,timeval when)
```

Реализация для этой записи пока не установлена.

<a id="sym-887945"></a>

## vrpn_Shared_int32::register_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 267 · prototype

```
void vrpn_Shared_int32::register_handler(vrpnSharedIntCallback,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-887946"></a>

## vrpn_Shared_int32::unregister_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 268 · prototype

```
void vrpn_Shared_int32::unregister_handler(vrpnSharedIntCallback,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-887947"></a>

## vrpn_Shared_int32::register_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 269 · prototype

```
void vrpn_Shared_int32::register_handler(vrpnTimedSharedIntCallback,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-887948"></a>

## vrpn_Shared_int32::unregister_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 270 · prototype

```
void vrpn_Shared_int32::unregister_handler(vrpnTimedSharedIntCallback,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-887949"></a>

## vrpn_Shared_int32::setSerializerPolicy

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 275 · prototype

```
void vrpn_Shared_int32::setSerializerPolicy(vrpn_SerializerPolicy policy=vrpn_ACCEPT,vrpnSharedIntSerializerPolicy f=NULL,void * userdata=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-887950"></a>

## vrpn_Shared_int32::set

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 300 · prototype

```
vrpn_Shared_int32 & vrpn_Shared_int32::set(vrpn_int32,timeval,vrpn_bool isLocalSet,vrpn_LamportTimestamp * =NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-887951"></a>

## vrpn_Shared_int32::shouldAcceptUpdate

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 303 · prototype

```
vrpn_bool vrpn_Shared_int32::shouldAcceptUpdate(vrpn_int32 newValue,timeval when,vrpn_bool isLocalSet,vrpn_LamportTimestamp *)
```

Реализация для этой записи пока не установлена.

<a id="sym-887952"></a>

## vrpn_Shared_int32::sendUpdate

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 307 · prototype

```
void vrpn_Shared_int32::sendUpdate(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887953"></a>

## vrpn_Shared_int32::sendUpdate

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 308 · prototype

```
void vrpn_Shared_int32::sendUpdate(vrpn_int32 newValue,timeval when)
```

Реализация для этой записи пока не установлена.

<a id="sym-887954"></a>

## vrpn_Shared_int32::encode

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 310 · prototype

```
void vrpn_Shared_int32::encode(char ** buffer,vrpn_int32 * len,vrpn_int32 newValue,timeval when) const
```

Реализация для этой записи пока не установлена.

<a id="sym-887955"></a>

## vrpn_Shared_int32::encodeLamport

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 312 · prototype

```
void vrpn_Shared_int32::encodeLamport(char ** buffer,vrpn_int32 * len,vrpn_int32 newValue,timeval when,vrpn_LamportTimestamp * t) const
```

Реализация для этой записи пока не установлена.

<a id="sym-887956"></a>

## vrpn_Shared_int32::decode

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 319 · prototype

```
void vrpn_Shared_int32::decode(const char ** buffer,vrpn_int32 * len,vrpn_int32 * newValue,timeval * when) const
```

Комментарий исходника

```
We used to have sendUpdate() and encode() just read off of
d_value and d_lastUpdate, but that doesn't work when we're
serializing (VRPN_SO_DEFER_UPDATES), because we don't want
to change the local values but do want to send the new values
to the serializer.
```

<a id="sym-887957"></a>

## vrpn_Shared_int32::decodeLamport

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 321 · prototype

```
void vrpn_Shared_int32::decodeLamport(const char ** buffer,vrpn_int32 * len,vrpn_int32 * newValue,timeval * when,vrpn_LamportTimestamp ** t) const
```

Реализация для этой записи пока не установлена.

<a id="sym-887958"></a>

## vrpn_Shared_int32::yankCallbacks

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 325 · prototype

```
int vrpn_Shared_int32::yankCallbacks(vrpn_bool isLocal)
```

Реализация для этой записи пока не установлена.

<a id="sym-887959"></a>

## vrpn_Shared_int32::handleUpdate

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 333 · prototype

```
int vrpn_Shared_int32::handleUpdate(vrpn_HANDLERPARAM)
```

Реализация для этой записи пока не установлена.

<a id="sym-887960"></a>

## vrpn_Shared_int32::handle_lamportUpdate

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 335 · prototype

```
int VRPN_CALLBACK vrpn_Shared_int32::handle_lamportUpdate(void *,vrpn_HANDLERPARAM)
```

Реализация для этой записи пока не установлена.

<a id="sym-887961"></a>

## vrpn_Shared_int32_Server::vrpn_Shared_int32_Server

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 345 · prototype

```
vrpn_Shared_int32_Server::vrpn_Shared_int32_Server(const char * name,vrpn_int32 defaultValue=0,vrpn_int32 defaultMode=VRPN_SO_DEFAULT)
```

Реализация для этой записи пока не установлена.

<a id="sym-887962"></a>

## vrpn_Shared_int32_Server::~vrpn_Shared_int32_Server

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 347 · prototype

```
vrpn_Shared_int32_Server::~vrpn_Shared_int32_Server(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887963"></a>

## vrpn_Shared_int32_Server::operator =

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 349 · prototype

```
vrpn_Shared_int32_Server & vrpn_Shared_int32_Server::operator =(vrpn_int32 newValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-887964"></a>

## vrpn_Shared_int32_Server::bindConnection

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 351 · prototype

```
void vrpn_Shared_int32_Server::bindConnection(vrpn_Connection *)
```

Реализация для этой записи пока не установлена.

<a id="sym-887965"></a>

## vrpn_Shared_int32_Remote::vrpn_Shared_int32_Remote

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 359 · prototype

```
vrpn_Shared_int32_Remote::vrpn_Shared_int32_Remote(const char * name,vrpn_int32 defaultValue=0,vrpn_int32 defaultMode=VRPN_SO_DEFAULT)
```

Вхождение вызова · строки 359–360

```
359 В теле другой функции вызывается vrpn_Shared_int32_Remote(const char *name, vrpn_int32 defaultValue = 0, vrpn_int32 defaultMode = VRPN_SO_DEFAULT). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887966"></a>

## vrpn_Shared_int32_Remote::~vrpn_Shared_int32_Remote

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 361 · prototype

```
vrpn_Shared_int32_Remote::~vrpn_Shared_int32_Remote(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887967"></a>

## vrpn_Shared_int32_Remote::operator =

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 363 · prototype

```
vrpn_Shared_int32_Remote & vrpn_Shared_int32_Remote::operator =(vrpn_int32 newValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-887968"></a>

## vrpn_Shared_int32_Remote::bindConnection

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 365 · prototype

```
void vrpn_Shared_int32_Remote::bindConnection(vrpn_Connection *)
```

Реализация для этой записи пока не установлена.

<a id="sym-887969"></a>

## vrpn_Shared_float64::vrpn_Shared_float64

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 371 · prototype

```
vrpn_Shared_float64::vrpn_Shared_float64(const char * name,vrpn_float64 defaultValue=0.0,vrpn_int32 mode=VRPN_SO_DEFAULT)
```

Вхождение вызова · строки 371–372

```
371 В теле другой функции вызывается vrpn_Shared_float64(const char *name, vrpn_float64 defaultValue = 0.0, vrpn_int32 mode = VRPN_SO_DEFAULT). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887970"></a>

## vrpn_Shared_float64::~vrpn_Shared_float64

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 373 · prototype

```
vrpn_Shared_float64::~vrpn_Shared_float64(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887971"></a>

## vrpn_Shared_float64::value

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 377 · prototype

```
vrpn_float64 vrpn_Shared_float64::value(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-887972"></a>

## vrpn_Shared_float64::operator vrpn_float64

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 378 · prototype

```
vrpn_Shared_float64::operator vrpn_float64() const
```

Реализация для этой записи пока не установлена.

<a id="sym-887973"></a>

## vrpn_Shared_float64::operator =

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 382 · prototype

```
vrpn_Shared_float64 & vrpn_Shared_float64::operator =(vrpn_float64 newValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-887974"></a>

## vrpn_Shared_float64::set

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 385 · prototype

```
vrpn_Shared_float64 & vrpn_Shared_float64::set(vrpn_float64 newValue,timeval when)
```

Реализация для этой записи пока не установлена.

<a id="sym-887975"></a>

## vrpn_Shared_float64::register_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 388 · prototype

```
void vrpn_Shared_float64::register_handler(vrpnSharedFloatCallback,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-887976"></a>

## vrpn_Shared_float64::unregister_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 389 · prototype

```
void vrpn_Shared_float64::unregister_handler(vrpnSharedFloatCallback,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-887977"></a>

## vrpn_Shared_float64::register_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 390 · prototype

```
void vrpn_Shared_float64::register_handler(vrpnTimedSharedFloatCallback,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-887978"></a>

## vrpn_Shared_float64::unregister_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 391 · prototype

```
void vrpn_Shared_float64::unregister_handler(vrpnTimedSharedFloatCallback,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-887979"></a>

## vrpn_Shared_float64::setSerializerPolicy

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 396 · prototype

```
void vrpn_Shared_float64::setSerializerPolicy(vrpn_SerializerPolicy policy=vrpn_ACCEPT,vrpnSharedFloatSerializerPolicy f=NULL,void * userdata=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-887980"></a>

## vrpn_Shared_float64::set

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 425 · prototype

```
vrpn_Shared_float64 & vrpn_Shared_float64::set(vrpn_float64,timeval,vrpn_bool isLocalSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-887981"></a>

## vrpn_Shared_float64::shouldAcceptUpdate

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 427 · prototype

```
vrpn_bool vrpn_Shared_float64::shouldAcceptUpdate(vrpn_float64 newValue,timeval when,vrpn_bool isLocalSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-887982"></a>

## vrpn_Shared_float64::sendUpdate

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 430 · prototype

```
void vrpn_Shared_float64::sendUpdate(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887983"></a>

## vrpn_Shared_float64::sendUpdate

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 431 · prototype

```
void vrpn_Shared_float64::sendUpdate(vrpn_float64 newValue,timeval when)
```

Реализация для этой записи пока не установлена.

<a id="sym-887984"></a>

## vrpn_Shared_float64::encode

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 432 · prototype

```
void vrpn_Shared_float64::encode(char ** buffer,vrpn_int32 * len,vrpn_float64 newValue,timeval when) const
```

Реализация для этой записи пока не установлена.

<a id="sym-887985"></a>

## vrpn_Shared_float64::decode

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 434 · prototype

```
void vrpn_Shared_float64::decode(const char ** buffer,vrpn_int32 * len,vrpn_float64 * newValue,timeval * when) const
```

Реализация для этой записи пока не установлена.

<a id="sym-887986"></a>

## vrpn_Shared_float64::yankCallbacks

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 437 · prototype

```
int vrpn_Shared_float64::yankCallbacks(vrpn_bool isLocal)
```

Реализация для этой записи пока не установлена.

<a id="sym-887987"></a>

## vrpn_Shared_float64::handleUpdate

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 440 · prototype

```
int vrpn_Shared_float64::handleUpdate(vrpn_HANDLERPARAM)
```

Реализация для этой записи пока не установлена.

<a id="sym-887988"></a>

## vrpn_Shared_float64::handle_lamportUpdate

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 441 · prototype

```
int VRPN_CALLBACK vrpn_Shared_float64::handle_lamportUpdate(void *,vrpn_HANDLERPARAM)
```

Реализация для этой записи пока не установлена.

<a id="sym-887989"></a>

## vrpn_Shared_float64_Server::vrpn_Shared_float64_Server

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 447 · prototype

```
vrpn_Shared_float64_Server::vrpn_Shared_float64_Server(const char * name,vrpn_float64 defaultValue=0,vrpn_int32 defaultMode=VRPN_SO_DEFAULT)
```

Реализация для этой записи пока не установлена.

<a id="sym-887990"></a>

## vrpn_Shared_float64_Server::~vrpn_Shared_float64_Server

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 449 · prototype

```
vrpn_Shared_float64_Server::~vrpn_Shared_float64_Server(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887991"></a>

## vrpn_Shared_float64_Server::operator =

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 451 · prototype

```
vrpn_Shared_float64_Server & vrpn_Shared_float64_Server::operator =(vrpn_float64 newValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-887992"></a>

## vrpn_Shared_float64_Server::bindConnection

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 453 · prototype

```
void vrpn_Shared_float64_Server::bindConnection(vrpn_Connection *)
```

Реализация для этой записи пока не установлена.

<a id="sym-887993"></a>

## vrpn_Shared_float64_Remote::vrpn_Shared_float64_Remote

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 461 · prototype

```
vrpn_Shared_float64_Remote::vrpn_Shared_float64_Remote(const char * name,vrpn_float64 defaultValue=0,vrpn_int32 defaultMode=VRPN_SO_DEFAULT)
```

Вхождение вызова · строки 461–462

```
461 В теле другой функции вызывается vrpn_Shared_float64_Remote(const char *name, vrpn_float64 defaultValue = 0, vrpn_int32 defaultMode = VRPN_SO_DEFAULT). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887994"></a>

## vrpn_Shared_float64_Remote::~vrpn_Shared_float64_Remote

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 463 · prototype

```
vrpn_Shared_float64_Remote::~vrpn_Shared_float64_Remote(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887995"></a>

## vrpn_Shared_float64_Remote::operator =

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 465 · prototype

```
vrpn_Shared_float64_Remote & vrpn_Shared_float64_Remote::operator =(vrpn_float64 newValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-887996"></a>

## vrpn_Shared_float64_Remote::bindConnection

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 467 · prototype

```
void vrpn_Shared_float64_Remote::bindConnection(vrpn_Connection *)
```

Реализация для этой записи пока не установлена.

<a id="sym-887997"></a>

## vrpn_Shared_String::vrpn_Shared_String

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 473 · prototype

```
vrpn_Shared_String::vrpn_Shared_String(const char * name,const char * defaultValue=NULL,vrpn_int32 mode=VRPN_SO_DEFAULT)
```

Вхождение вызова · строки 473–474

```
473 В теле другой функции вызывается vrpn_Shared_String(const char *name, const char *defaultValue = NULL, vrpn_int32 mode = VRPN_SO_DEFAULT). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-887998"></a>

## vrpn_Shared_String::~vrpn_Shared_String

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 475 · prototype

```
vrpn_Shared_String::~vrpn_Shared_String(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-887999"></a>

## vrpn_Shared_String::value

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 479 · prototype

```
const char * vrpn_Shared_String::value(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-888000"></a>

## vrpn_Shared_String::operator const char*

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_SharedObject.h, строка 480 · prototype

```
vrpn_Shared_String::operator const char*() const
```

Реализация для этой записи пока не установлена.

