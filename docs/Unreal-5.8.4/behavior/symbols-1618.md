# Записи 1617001–1618000

[По модулям](README.md) · [Предыдущий том](symbols-1617.md) · [Следующий том](symbols-1619.md)

<a id="sym-1617001"></a>

## boost::asio::generic::detail::endpoint::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/detail/endpoint.hpp, строка 120 · prototype

```
BOOST_ASIO_DECL void boost::asio::generic::detail::endpoint::init(const void * sock_addr,std::size_t sock_addr_size,int sock_protocol)
```

Комментарий исходника

```
Initialise with a specified memory.
```

<a id="sym-1617002"></a>

## boost::asio::generic::detail::endpoint::endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/detail/impl/endpoint.ipp, строка 35 · function

```
boost::asio::generic::detail::endpoint::endpoint()
```

Передаёт управление init с аргументами 0, 0, 0. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает init(0, 0, 0)
```

<a id="sym-1617003"></a>

## boost::asio::generic::detail::endpoint::endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/detail/impl/endpoint.ipp, строка 40 · function

```
boost::asio::generic::detail::endpoint::endpoint(const void * sock_addr,std::size_t sock_addr_size,int sock_protocol)
```

Передаёт управление init с аргументами sock_addr, sock_addr_size, sock_protocol. Сам вызов записан как отдельная инструкция.

AST · строки 40–44

```
43 Вызывает init(sock_addr, sock_addr_size, sock_protocol)
```

<a id="sym-1617004"></a>

## boost::asio::generic::detail::endpoint::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/detail/impl/endpoint.ipp, строка 46 · function

```
void boost::asio::generic::detail::endpoint::resize(std::size_t new_size)
```

AST · строки 46–58

```
48 Если (new_size > sizeof(boost::asio::detail::sockaddr_storage_type))
50   Объявляет — boost::system::error_code ec(boost::asio::error::invalid_argument);
51   Вызывает boost::asio::detail::throw_error(ec)
53 Иначе
55   Записывает в size_ значение new_size
56   Записывает в protocol_ значение 0
```

<a id="sym-1617005"></a>

## boost::asio::generic::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/detail/impl/endpoint.ipp, строка 60 · function

```
bool boost::asio::generic::detail::operator ==(const endpoint & e1,const endpoint & e2)
```

AST · строки 60–64

```
62 Объявляет — using namespace std;
63 Возвращает e1.size() == e2.size() && memcmp(e1.data(), e2.data(), e1.size()) == 0
```

<a id="sym-1617006"></a>

## boost::asio::generic::detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/detail/impl/endpoint.ipp, строка 66 · function

```
bool boost::asio::generic::detail::operator <(const endpoint & e1,const endpoint & e2)
```

AST · строки 66–85

```
68 Если (e1.protocol() < e2.protocol())
69   Возвращает true
71 Если (e1.protocol() > e2.protocol())
72   Возвращает false
74 Объявляет — using namespace std;
75 Объявляет — std::size_t compare_size = e1.size() < e2.size() ? e1.size() : e2.size();
76 Объявляет — int compare_result = memcmp(e1.data(), e2.data(), compare_size);
78 Если (compare_result < 0)
79   Возвращает true
81 Если (compare_result > 0)
82   Возвращает false
84 Возвращает e1.size() < e2.size()
```

<a id="sym-1617007"></a>

## boost::asio::generic::detail::endpoint::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/detail/impl/endpoint.ipp, строка 87 · function

```
void boost::asio::generic::detail::endpoint::init(const void * sock_addr,std::size_t sock_addr_size,int sock_protocol)
```

AST · строки 87–103

```
90 Если (sock_addr_size > sizeof(boost::asio::detail::sockaddr_storage_type))
92   Объявляет — boost::system::error_code ec(boost::asio::error::invalid_argument);
93   Вызывает boost::asio::detail::throw_error(ec)
96 Объявляет — using namespace std;
97 Вызывает memset(&data_.generic, 0, sizeof(boost::asio::detail::sockaddr_storage_type))
98 Если (sock_addr_size > 0)
99   Вызывает memcpy(&data_.generic, sock_addr, sock_addr_size)
101 Записывает в size_ значение sock_addr_size
102 Записывает в protocol_ значение sock_protocol
```

<a id="sym-1617008"></a>

## boost::asio::generic::raw_protocol::raw_protocol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/raw_protocol.hpp, строка 54 · function

```
boost::asio::generic::raw_protocol::raw_protocol(int address_family,int socket_protocol)
```

AST · строки 54–58

```
55 Инициализирует — : family_(address_family), protocol_(socket_protocol)
57 Пустое тело функции.
```

<a id="sym-1617009"></a>

## boost::asio::generic::raw_protocol::raw_protocol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/raw_protocol.hpp, строка 65 · function

```
boost::asio::generic::raw_protocol::raw_protocol(const Protocol & source_protocol)
```

AST · строки 65–74

```
66 Инициализирует — : family_(source_protocol.family()), protocol_(source_protocol.protocol())
69 Если (source_protocol.type() != type())
71   Объявляет — std::bad_cast ex;
72   Вызывает boost::asio::detail::throw_exception(ex)
```

<a id="sym-1617010"></a>

## boost::asio::generic::raw_protocol::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/raw_protocol.hpp, строка 77 · function

```
int boost::asio::generic::raw_protocol::type() const
```

Возвращает результат BOOST_ASIO_OS_DEF с аргументами SOCK_RAW. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает BOOST_ASIO_OS_DEF(SOCK_RAW)
```

<a id="sym-1617011"></a>

## boost::asio::generic::raw_protocol::protocol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/raw_protocol.hpp, строка 83 · function

```
int boost::asio::generic::raw_protocol::protocol() const
```

AST · строки 83–86

```
85 Возвращает protocol_
```

<a id="sym-1617012"></a>

## boost::asio::generic::raw_protocol::family

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/raw_protocol.hpp, строка 89 · function

```
int boost::asio::generic::raw_protocol::family() const
```

AST · строки 89–92

```
91 Возвращает family_
```

<a id="sym-1617013"></a>

## boost::asio::generic::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/raw_protocol.hpp, строка 95 · function

```
bool boost::asio::generic::operator ==(const raw_protocol & p1,const raw_protocol & p2)
```

AST · строки 95–98

```
97 Возвращает p1.family_ == p2.family_ && p1.protocol_ == p2.protocol_
```

<a id="sym-1617014"></a>

## boost::asio::generic::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/raw_protocol.hpp, строка 101 · function

```
bool boost::asio::generic::operator !=(const raw_protocol & p1,const raw_protocol & p2)
```

AST · строки 101–104

```
103 Возвращает !(p1 == p2)
```

<a id="sym-1617015"></a>

## boost::asio::generic::seq_packet_protocol::seq_packet_protocol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/seq_packet_protocol.hpp, строка 52 · function

```
boost::asio::generic::seq_packet_protocol::seq_packet_protocol(int address_family,int socket_protocol)
```

AST · строки 52–56

```
53 Инициализирует — : family_(address_family), protocol_(socket_protocol)
55 Пустое тело функции.
```

<a id="sym-1617016"></a>

## boost::asio::generic::seq_packet_protocol::seq_packet_protocol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/seq_packet_protocol.hpp, строка 64 · function

```
boost::asio::generic::seq_packet_protocol::seq_packet_protocol(const Protocol & source_protocol)
```

AST · строки 64–73

```
65 Инициализирует — : family_(source_protocol.family()), protocol_(source_protocol.protocol())
68 Если (source_protocol.type() != type())
70   Объявляет — std::bad_cast ex;
71   Вызывает boost::asio::detail::throw_exception(ex)
```

<a id="sym-1617017"></a>

## boost::asio::generic::seq_packet_protocol::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/seq_packet_protocol.hpp, строка 76 · function

```
int boost::asio::generic::seq_packet_protocol::type() const
```

Возвращает результат BOOST_ASIO_OS_DEF с аргументами SOCK_SEQPACKET. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает BOOST_ASIO_OS_DEF(SOCK_SEQPACKET)
```

<a id="sym-1617018"></a>

## boost::asio::generic::seq_packet_protocol::protocol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/seq_packet_protocol.hpp, строка 82 · function

```
int boost::asio::generic::seq_packet_protocol::protocol() const
```

AST · строки 82–85

```
84 Возвращает protocol_
```

<a id="sym-1617019"></a>

## boost::asio::generic::seq_packet_protocol::family

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/seq_packet_protocol.hpp, строка 88 · function

```
int boost::asio::generic::seq_packet_protocol::family() const
```

AST · строки 88–91

```
90 Возвращает family_
```

<a id="sym-1617020"></a>

## boost::asio::generic::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/seq_packet_protocol.hpp, строка 94 · function

```
bool boost::asio::generic::operator ==(const seq_packet_protocol & p1,const seq_packet_protocol & p2)
```

AST · строки 94–98

```
97 Возвращает p1.family_ == p2.family_ && p1.protocol_ == p2.protocol_
```

<a id="sym-1617021"></a>

## boost::asio::generic::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/seq_packet_protocol.hpp, строка 101 · function

```
bool boost::asio::generic::operator !=(const seq_packet_protocol & p1,const seq_packet_protocol & p2)
```

AST · строки 101–105

```
104 Возвращает !(p1 == p2)
```

<a id="sym-1617022"></a>

## boost::asio::generic::stream_protocol::stream_protocol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/stream_protocol.hpp, строка 55 · function

```
boost::asio::generic::stream_protocol::stream_protocol(int address_family,int socket_protocol)
```

AST · строки 55–59

```
56 Инициализирует — : family_(address_family), protocol_(socket_protocol)
58 Пустое тело функции.
```

<a id="sym-1617023"></a>

## boost::asio::generic::stream_protocol::stream_protocol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/stream_protocol.hpp, строка 66 · function

```
boost::asio::generic::stream_protocol::stream_protocol(const Protocol & source_protocol)
```

AST · строки 66–75

```
67 Инициализирует — : family_(source_protocol.family()), protocol_(source_protocol.protocol())
70 Если (source_protocol.type() != type())
72   Объявляет — std::bad_cast ex;
73   Вызывает boost::asio::detail::throw_exception(ex)
```

<a id="sym-1617024"></a>

## boost::asio::generic::stream_protocol::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/stream_protocol.hpp, строка 78 · function

```
int boost::asio::generic::stream_protocol::type() const
```

Возвращает результат BOOST_ASIO_OS_DEF с аргументами SOCK_STREAM. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает BOOST_ASIO_OS_DEF(SOCK_STREAM)
```

<a id="sym-1617025"></a>

## boost::asio::generic::stream_protocol::protocol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/stream_protocol.hpp, строка 84 · function

```
int boost::asio::generic::stream_protocol::protocol() const
```

AST · строки 84–87

```
86 Возвращает protocol_
```

<a id="sym-1617026"></a>

## boost::asio::generic::stream_protocol::family

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/stream_protocol.hpp, строка 90 · function

```
int boost::asio::generic::stream_protocol::family() const
```

AST · строки 90–93

```
92 Возвращает family_
```

<a id="sym-1617027"></a>

## boost::asio::generic::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/stream_protocol.hpp, строка 96 · function

```
bool boost::asio::generic::operator ==(const stream_protocol & p1,const stream_protocol & p2)
```

AST · строки 96–99

```
98 Возвращает p1.family_ == p2.family_ && p1.protocol_ == p2.protocol_
```

<a id="sym-1617028"></a>

## boost::asio::generic::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/stream_protocol.hpp, строка 102 · function

```
bool boost::asio::generic::operator !=(const stream_protocol & p1,const stream_protocol & p2)
```

AST · строки 102–105

```
104 Возвращает !(p1 == p2)
```

<a id="sym-1617029"></a>

## boost::asio::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/handler_continuation_hook.hpp, строка 46 · function

```
bool boost::asio::asio_handler_is_continuation(...)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–49

```
48 Возвращает false
```

<a id="sym-1617030"></a>

## boost::asio::detail::initiate_immediate::initiate_immediate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/immediate.hpp, строка 35 · function

```
boost::asio::detail::initiate_immediate::initiate_immediate(const Executor & ex)
```

AST · строки 35–38

```
36 Инициализирует — : ex_(ex)
37 Пустое тело функции.
```

<a id="sym-1617031"></a>

## boost::asio::detail::initiate_immediate::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/immediate.hpp, строка 40 · function

```
executor_type boost::asio::detail::initiate_immediate::get_executor() const
```

AST · строки 40–43

```
42 Возвращает ex_
```

<a id="sym-1617032"></a>

## boost::asio::detail::initiate_immediate::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/immediate.hpp, строка 46 · function

```
void boost::asio::detail::initiate_immediate::operator ()(CompletionHandler && handler) const
```

AST · строки 46–52

```
48 Объявляет — typename associated_immediate_executor< CompletionHandler, executor_type>::type ex = (get_associated_immediate_executor)(handler, ex_);
51 Вызывает (dispatch)(ex, static_cast<CompletionHandler&&>(handler))
```

<a id="sym-1617033"></a>

## boost::asio::async_immediate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/immediate.hpp, строка 83 · function

```
decltype(async_initiate<NullaryToken,void ()> (declval<detail::initiate_immediate<Executor>> (),token)) boost::asio::async_immediate(const Executor & ex,NullaryToken && token=default_completion_token_t<Executor> (),constraint_t<(execution::is_executor<Executor>::value && can_require<Executor,execution::blocking_t::never_t>::value)||is_executor<Executor>::value>=0)
```

AST · строки 83–96

```
94 Возвращает async_initiate<NullaryToken, void()>( detail::initiate_immediate<Executor>(ex), token)
```

<a id="sym-1617034"></a>

## boost::asio::async_immediate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/immediate.hpp, строка 122 · function

```
decltype(async_initiate<NullaryToken,void ()> (declval<detail::initiate_immediate<typename ExecutionContext::executor_type>> (),token)) boost::asio::async_immediate(ExecutionContext & ctx,NullaryToken && token=default_completion_token_t<typename ExecutionContext::executor_type> (),constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 122–137

```
133 Возвращает async_initiate<NullaryToken, void()>( detail::initiate_immediate< typename ExecutionContext::executor_type>( ctx.get_executor()), token)
```

<a id="sym-1617035"></a>

## boost::asio::any_completion_executor::any_completion_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/any_completion_executor.ipp, строка 29 · function

```
boost::asio::any_completion_executor::any_completion_executor()
```

AST · строки 29–32

```
30 Инициализирует — : base_type()
31 Пустое тело функции.
```

<a id="sym-1617036"></a>

## boost::asio::any_completion_executor::any_completion_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/any_completion_executor.ipp, строка 34 · function

```
boost::asio::any_completion_executor::any_completion_executor(nullptr_t)
```

AST · строки 34–37

```
35 Инициализирует — : base_type(nullptr_t())
36 Пустое тело функции.
```

<a id="sym-1617037"></a>

## boost::asio::any_completion_executor::any_completion_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/any_completion_executor.ipp, строка 39 · function

```
boost::asio::any_completion_executor::any_completion_executor(const any_completion_executor & e)
```

AST · строки 39–43

```
41 Инициализирует — : base_type(static_cast<const base_type&>(e))
42 Пустое тело функции.
```

<a id="sym-1617038"></a>

## boost::asio::any_completion_executor::any_completion_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/any_completion_executor.ipp, строка 45 · function

```
boost::asio::any_completion_executor::any_completion_executor(std::nothrow_t,const any_completion_executor & e)
```

AST · строки 45–49

```
47 Инициализирует — : base_type(static_cast<const base_type&>(e))
48 Пустое тело функции.
```

<a id="sym-1617039"></a>

## boost::asio::any_completion_executor::any_completion_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/any_completion_executor.ipp, строка 51 · function

```
boost::asio::any_completion_executor::any_completion_executor(any_completion_executor && e)
```

AST · строки 51–55

```
53 Инициализирует — : base_type(static_cast<base_type&&>(e))
54 Пустое тело функции.
```

<a id="sym-1617040"></a>

## boost::asio::any_completion_executor::any_completion_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/any_completion_executor.ipp, строка 57 · function

```
boost::asio::any_completion_executor::any_completion_executor(std::nothrow_t,any_completion_executor && e)
```

AST · строки 57–61

```
59 Инициализирует — : base_type(static_cast<base_type&&>(e))
60 Пустое тело функции.
```

<a id="sym-1617041"></a>

## boost::asio::any_completion_executor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/any_completion_executor.ipp, строка 63 · function

```
any_completion_executor & boost::asio::any_completion_executor::operator =(const any_completion_executor & e)
```

Границы Ctags · строки 63–68

```
66 Вызывает base_type::operator=(static_cast<const base_type&>(e))
67 Возвращает *this
```

<a id="sym-1617042"></a>

## boost::asio::any_completion_executor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/any_completion_executor.ipp, строка 70 · function

```
any_completion_executor & boost::asio::any_completion_executor::operator =(any_completion_executor && e)
```

Границы Ctags · строки 70–75

```
73 Вызывает base_type::operator=(static_cast<base_type&&>(e))
74 Возвращает *this
```

<a id="sym-1617043"></a>

## boost::asio::any_completion_executor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/any_completion_executor.ipp, строка 77 · function

```
any_completion_executor & boost::asio::any_completion_executor::operator =(nullptr_t)
```

Границы Ctags · строки 77–81

```
79 Вызывает base_type::operator=(nullptr_t())
80 Возвращает *this
```

<a id="sym-1617044"></a>

## boost::asio::any_completion_executor::~any_completion_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/any_completion_executor.ipp, строка 83 · function

```
boost::asio::any_completion_executor::~any_completion_executor()
```

AST · строки 83–85

```
84 Пустое тело функции.
```

<a id="sym-1617045"></a>

## boost::asio::any_completion_executor::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/any_completion_executor.ipp, строка 87 · function

```
void boost::asio::any_completion_executor::swap(any_completion_executor & other)
```

AST · строки 87–91

```
90 Вызывает static_cast<base_type&>(*this).swap(static_cast<base_type&>(other))
```

<a id="sym-1617046"></a>

## boost::asio::any_completion_executor::prefer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/any_completion_executor.ipp, строка 94 · function

```
any_completion_executor boost::asio::any_completion_executor::prefer(const execution::outstanding_work_t::tracked_t & p,int) const
```

AST · строки 94–98

```
97 Возвращает static_cast<const base_type&>(*this).prefer(p)
```

<a id="sym-1617047"></a>

## boost::asio::any_completion_executor::prefer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/any_completion_executor.ipp, строка 101 · function

```
any_completion_executor boost::asio::any_completion_executor::prefer(const execution::outstanding_work_t::untracked_t & p,int) const
```

AST · строки 101–105

```
104 Возвращает static_cast<const base_type&>(*this).prefer(p)
```

<a id="sym-1617048"></a>

## boost::asio::any_completion_executor::prefer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/any_completion_executor.ipp, строка 108 · function

```
any_completion_executor boost::asio::any_completion_executor::prefer(const execution::relationship_t::fork_t & p,int) const
```

AST · строки 108–112

```
111 Возвращает static_cast<const base_type&>(*this).prefer(p)
```

<a id="sym-1617049"></a>

## boost::asio::any_completion_executor::prefer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/any_completion_executor.ipp, строка 115 · function

```
any_completion_executor boost::asio::any_completion_executor::prefer(const execution::relationship_t::continuation_t & p,int) const
```

AST · строки 115–119

```
118 Возвращает static_cast<const base_type&>(*this).prefer(p)
```

<a id="sym-1617050"></a>

## boost::asio::any_io_executor::any_io_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/any_io_executor.ipp, строка 29 · function

```
boost::asio::any_io_executor::any_io_executor()
```

AST · строки 29–32

```
30 Инициализирует — : base_type()
31 Пустое тело функции.
```

<a id="sym-1617051"></a>

## boost::asio::any_io_executor::any_io_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/any_io_executor.ipp, строка 34 · function

```
boost::asio::any_io_executor::any_io_executor(nullptr_t)
```

AST · строки 34–37

```
35 Инициализирует — : base_type(nullptr_t())
36 Пустое тело функции.
```

<a id="sym-1617052"></a>

## boost::asio::any_io_executor::any_io_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/any_io_executor.ipp, строка 39 · function

```
boost::asio::any_io_executor::any_io_executor(const any_io_executor & e)
```

AST · строки 39–42

```
40 Инициализирует — : base_type(static_cast<const base_type&>(e))
41 Пустое тело функции.
```

<a id="sym-1617053"></a>

## boost::asio::any_io_executor::any_io_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/any_io_executor.ipp, строка 44 · function

```
boost::asio::any_io_executor::any_io_executor(std::nothrow_t,const any_io_executor & e)
```

AST · строки 44–48

```
46 Инициализирует — : base_type(static_cast<const base_type&>(e))
47 Пустое тело функции.
```

<a id="sym-1617054"></a>

## boost::asio::any_io_executor::any_io_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/any_io_executor.ipp, строка 50 · function

```
boost::asio::any_io_executor::any_io_executor(any_io_executor && e)
```

AST · строки 50–53

```
51 Инициализирует — : base_type(static_cast<base_type&&>(e))
52 Пустое тело функции.
```

<a id="sym-1617055"></a>

## boost::asio::any_io_executor::any_io_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/any_io_executor.ipp, строка 55 · function

```
boost::asio::any_io_executor::any_io_executor(std::nothrow_t,any_io_executor && e)
```

AST · строки 55–58

```
56 Инициализирует — : base_type(static_cast<base_type&&>(e))
57 Пустое тело функции.
```

<a id="sym-1617056"></a>

## boost::asio::any_io_executor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/any_io_executor.ipp, строка 60 · function

```
any_io_executor & boost::asio::any_io_executor::operator =(const any_io_executor & e)
```

Границы Ctags · строки 60–64

```
62 Вызывает base_type::operator=(static_cast<const base_type&>(e))
63 Возвращает *this
```

<a id="sym-1617057"></a>

## boost::asio::any_io_executor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/any_io_executor.ipp, строка 66 · function

```
any_io_executor & boost::asio::any_io_executor::operator =(any_io_executor && e)
```

Границы Ctags · строки 66–70

```
68 Вызывает base_type::operator=(static_cast<base_type&&>(e))
69 Возвращает *this
```

<a id="sym-1617058"></a>

## boost::asio::any_io_executor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/any_io_executor.ipp, строка 72 · function

```
any_io_executor & boost::asio::any_io_executor::operator =(nullptr_t)
```

Границы Ctags · строки 72–76

```
74 Вызывает base_type::operator=(nullptr_t())
75 Возвращает *this
```

<a id="sym-1617059"></a>

## boost::asio::any_io_executor::~any_io_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/any_io_executor.ipp, строка 78 · function

```
boost::asio::any_io_executor::~any_io_executor()
```

AST · строки 78–80

```
79 Пустое тело функции.
```

<a id="sym-1617060"></a>

## boost::asio::any_io_executor::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/any_io_executor.ipp, строка 82 · function

```
void boost::asio::any_io_executor::swap(any_io_executor & other)
```

AST · строки 82–85

```
84 Вызывает static_cast<base_type&>(*this).swap(static_cast<base_type&>(other))
```

<a id="sym-1617061"></a>

## boost::asio::any_io_executor::require

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/any_io_executor.ipp, строка 88 · function

```
any_io_executor boost::asio::any_io_executor::require(const execution::blocking_t::never_t & p,int) const
```

AST · строки 88–92

```
91 Возвращает static_cast<const base_type&>(*this).require(p)
```

<a id="sym-1617062"></a>

## boost::asio::any_io_executor::prefer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/any_io_executor.ipp, строка 95 · function

```
any_io_executor boost::asio::any_io_executor::prefer(const execution::blocking_t::possibly_t & p,int) const
```

AST · строки 95–99

```
98 Возвращает static_cast<const base_type&>(*this).prefer(p)
```

<a id="sym-1617063"></a>

## boost::asio::any_io_executor::prefer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/any_io_executor.ipp, строка 102 · function

```
any_io_executor boost::asio::any_io_executor::prefer(const execution::outstanding_work_t::tracked_t & p,int) const
```

AST · строки 102–106

```
105 Возвращает static_cast<const base_type&>(*this).prefer(p)
```

<a id="sym-1617064"></a>

## boost::asio::any_io_executor::prefer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/any_io_executor.ipp, строка 109 · function

```
any_io_executor boost::asio::any_io_executor::prefer(const execution::outstanding_work_t::untracked_t & p,int) const
```

AST · строки 109–113

```
112 Возвращает static_cast<const base_type&>(*this).prefer(p)
```

<a id="sym-1617065"></a>

## boost::asio::any_io_executor::prefer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/any_io_executor.ipp, строка 116 · function

```
any_io_executor boost::asio::any_io_executor::prefer(const execution::relationship_t::fork_t & p,int) const
```

AST · строки 116–120

```
119 Возвращает static_cast<const base_type&>(*this).prefer(p)
```

<a id="sym-1617066"></a>

## boost::asio::any_io_executor::prefer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/any_io_executor.ipp, строка 123 · function

```
any_io_executor boost::asio::any_io_executor::prefer(const execution::relationship_t::continuation_t & p,int) const
```

AST · строки 123–127

```
126 Возвращает static_cast<const base_type&>(*this).prefer(p)
```

<a id="sym-1617067"></a>

## boost::asio::detail::append_handler::append_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/append.hpp, строка 40 · function

```
boost::asio::detail::append_handler::append_handler(H && handler,std::tuple<Values...> values)
```

AST · строки 40–44

```
41 Инициализирует — : handler_(static_cast<H&&>(handler)), values_(static_cast<std::tuple<Values...>&&>(values))
43 Пустое тело функции.
```

<a id="sym-1617068"></a>

## boost::asio::detail::append_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/append.hpp, строка 47 · function

```
void boost::asio::detail::append_handler::operator ()(Args &&...args)
```

AST · строки 47–52

```
49 Вызывает this->invoke( index_sequence_for<Values...>{}, static_cast<Args&&>(args)...)
```

<a id="sym-1617069"></a>

## boost::asio::detail::append_handler::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/append.hpp, строка 55 · function

```
void boost::asio::detail::append_handler::invoke(index_sequence<I...>,Args &&...args)
```

AST · строки 55–60

```
57 Вызывает static_cast<Handler&&>(handler_)( static_cast<Args&&>(args)..., static_cast<Values&&>(std::get<I>(values_))...)
```

<a id="sym-1617070"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/append.hpp, строка 68 · function

```
bool boost::asio::detail::asio_handler_is_continuation(append_handler<Handler> * this_handler)
```

Возвращает результат boost_asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–73

```
71 Возвращает boost_asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-1617071"></a>

## boost::asio::async_result::init_wrapper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/append.hpp, строка 103 · function

```
void boost::asio::async_result::init_wrapper::operator ()(Handler && handler,std::tuple<Values...> values,Args &&...args)
```

AST · строки 103–111

```
106 Вызывает static_cast<Initiation&&>(*this)( detail::append_handler<decay_t<Handler>, Values...>( static_cast<Handler&&>(handler), static_cast<std::tuple<Values...>&&>(values)), static_cast<Args&&>(args)...)
```

<a id="sym-1617072"></a>

## boost::asio::async_result::init_wrapper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/append.hpp, строка 114 · function

```
void boost::asio::async_result::init_wrapper::operator ()(Handler && handler,std::tuple<Values...> values,Args &&...args) const
```

AST · строки 114–122

```
117 Вызывает static_cast<const Initiation&>(*this)( detail::append_handler<decay_t<Handler>, Values...>( static_cast<Handler&&>(handler), static_cast<std::tuple<Values...>&&>(values)), static_cast<Args&&>(args)...)
```

<a id="sym-1617073"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/append.hpp, строка 126 · function

```
decltype(async_initiate<CompletionToken,signature> (declval<init_wrapper<decay_t<Initiation>>> (),token.token_,static_cast<std::tuple<Values...> &&> (token.values_),static_cast<Args &&> (args)...)) boost::asio::async_result::initiate(Initiation && initiation,RawCompletionToken && token,Args &&...args)
```

AST · строки 126–141

```
135 Возвращает async_initiate<CompletionToken, signature>( init_wrapper<decay_t<Initiation>>( static_cast<Initiation&&>(initiation)), token.token_, static_cast<std::tuple<Values...>&&>(token.values_), static_cast<Args&&>(args)...)
```

<a id="sym-1617074"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/append.hpp, строка 150 · function

```
Associator<Handler,DefaultCandidate>::type boost::asio::associator::get(const detail::append_handler<Handler,Values...> & h)
```

AST · строки 150–154

```
153 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1617075"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/append.hpp, строка 156 · function

```
auto boost::asio::associator::get(const detail::append_handler<Handler,Values...> & h,const DefaultCandidate & c)
```

AST · строки 156–161

```
160 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1617076"></a>

## boost::asio::detail::as_tuple_handler::as_tuple_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/as_tuple.hpp, строка 41 · function

```
boost::asio::detail::as_tuple_handler::as_tuple_handler(as_tuple_t<CompletionToken> e)
```

AST · строки 41–44

```
42 Инициализирует — : handler_(static_cast<CompletionToken&&>(e.token_))
43 Пустое тело функции.
```

<a id="sym-1617077"></a>

## boost::asio::detail::as_tuple_handler::as_tuple_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/as_tuple.hpp, строка 47 · function

```
boost::asio::detail::as_tuple_handler::as_tuple_handler(RedirectedHandler && h)
```

AST · строки 47–50

```
48 Инициализирует — : handler_(static_cast<RedirectedHandler&&>(h))
49 Пустое тело функции.
```

<a id="sym-1617078"></a>

## boost::asio::detail::as_tuple_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/as_tuple.hpp, строка 53 · function

```
void boost::asio::detail::as_tuple_handler::operator ()(Args &&...args)
```

AST · строки 53–57

```
55 Вызывает static_cast<Handler&&>(handler_)( std::make_tuple(static_cast<Args&&>(args)...))
```

<a id="sym-1617079"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/as_tuple.hpp, строка 64 · function

```
bool boost::asio::detail::asio_handler_is_continuation(as_tuple_handler<Handler> * this_handler)
```

Возвращает результат boost_asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–69

```
67 Возвращает boost_asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-1617080"></a>

## boost::asio::async_result::init_wrapper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/as_tuple.hpp, строка 129 · function

```
void boost::asio::async_result::init_wrapper::operator ()(Handler && handler,Args &&...args)
```

AST · строки 129–135

```
131 Вызывает static_cast<Initiation&&>(*this)( detail::as_tuple_handler<decay_t<Handler>>( static_cast<Handler&&>(handler)), static_cast<Args&&>(args)...)
```

<a id="sym-1617081"></a>

## boost::asio::async_result::init_wrapper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/as_tuple.hpp, строка 138 · function

```
void boost::asio::async_result::init_wrapper::operator ()(Handler && handler,Args &&...args) const
```

AST · строки 138–144

```
140 Вызывает static_cast<const Initiation&>(*this)( detail::as_tuple_handler<decay_t<Handler>>( static_cast<Handler&&>(handler)), static_cast<Args&&>(args)...)
```

<a id="sym-1617082"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/as_tuple.hpp, строка 148 · function

```
decltype(async_initiate<conditional_t<is_const<remove_reference_t<RawCompletionToken>>::value,const CompletionToken,CompletionToken>,typename detail::as_tuple_signature<Signatures>::type...> (init_wrapper<decay_t<Initiation>> (static_cast<Initiation &&> (initiation)),token.token_,static_cast<Args &&> (args)...)) boost::asio::async_result::initiate(Initiation && initiation,RawCompletionToken && token,Args &&...args)
```

AST · строки 148–168

```
160 Возвращает async_initiate< conditional_t< is_const<remove_reference_t<RawCompletionToken>>::value, const CompletionToken, CompletionToken>, typename detail::as_tuple_signature<Signatures>::type...>( init_wrapper<decay_t<Initiation>>( static_cast<Initiation&&>(initiation)), token.token_, static_cast<Args&&>(args)...)
```

<a id="sym-1617083"></a>

## boost::asio::async_result::init_wrapper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/as_tuple.hpp, строка 186 · function

```
void boost::asio::async_result::init_wrapper::operator ()(Handler && handler,Args &&...args)
```

AST · строки 186–192

```
188 Вызывает static_cast<Initiation&&>(*this)( detail::as_tuple_handler<decay_t<Handler>>( static_cast<Handler&&>(handler)), static_cast<Args&&>(args)...)
```

<a id="sym-1617084"></a>

## boost::asio::async_result::init_wrapper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/as_tuple.hpp, строка 195 · function

```
void boost::asio::async_result::init_wrapper::operator ()(Handler && handler,Args &&...args) const
```

AST · строки 195–201

```
197 Вызывает static_cast<const Initiation&>(*this)( detail::as_tuple_handler<decay_t<Handler>>( static_cast<Handler&&>(handler)), static_cast<Args&&>(args)...)
```

<a id="sym-1617085"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/as_tuple.hpp, строка 205 · function

```
decltype(async_initiate<conditional_t<is_const<remove_reference_t<RawCompletionToken>>::value,const CompletionToken,CompletionToken>,typename detail::as_tuple_signature<Signature>::type> (init_wrapper<decay_t<Initiation>> (static_cast<Initiation &&> (initiation)),token.token_,static_cast<Args &&> (args)...)) boost::asio::async_result::initiate(Initiation && initiation,RawCompletionToken && token,Args &&...args)
```

AST · строки 205–225

```
217 Возвращает async_initiate< conditional_t< is_const<remove_reference_t<RawCompletionToken>>::value, const CompletionToken, CompletionToken>, typename detail::as_tuple_signature<Signature>::type>( init_wrapper<decay_t<Initiation>>( static_cast<Initiation&&>(initiation)), token.token_, static_cast<Args&&>(args)...)
```

<a id="sym-1617086"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/as_tuple.hpp, строка 236 · function

```
Associator<Handler,DefaultCandidate>::type boost::asio::associator::get(const detail::as_tuple_handler<Handler> & h)
```

AST · строки 236–240

```
239 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1617087"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/as_tuple.hpp, строка 242 · function

```
auto boost::asio::associator::get(const detail::as_tuple_handler<Handler> & h,const DefaultCandidate & c)
```

AST · строки 242–247

```
246 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1617088"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/as_tuple.hpp, строка 254 · function

```
decltype(async_initiate<Signatures...> (static_cast<Initiation &&> (initiation),as_tuple_t<default_completion_token_t<associated_executor_t<Initiation>>>{},static_cast<Args &&> (args)...)) boost::asio::async_result::initiate(Initiation && initiation,RawCompletionToken &&,Args &&...args)
```

AST · строки 254–268

```
263 Возвращает async_initiate<Signatures...>( static_cast<Initiation&&>(initiation), as_tuple_t< default_completion_token_t<associated_executor_t<Initiation>>>{}, static_cast<Args&&>(args)...)
```

<a id="sym-1617089"></a>

## boost::asio::detail::awaitable_frame_base::operator new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 92 · function

```
void * boost::asio::detail::awaitable_frame_base::operator new(std::size_t size)
```

AST · строки 92–98

```
94 Возвращает boost::asio::detail::thread_info_base::allocate( boost::asio::detail::thread_info_base::awaitable_frame_tag(), boost::asio::detail::thread_context::top_of_thread_call_stack(), size)
```

<a id="sym-1617090"></a>

## boost::asio::detail::awaitable_frame_base::operator delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 100 · function

```
void boost::asio::detail::awaitable_frame_base::operator delete(void * pointer,std::size_t size)
```

AST · строки 100–106

```
102 Вызывает boost::asio::detail::thread_info_base::deallocate( boost::asio::detail::thread_info_base::awaitable_frame_tag(), boost::asio::detail::thread_context::top_of_thread_call_stack(), pointer, size)
```

<a id="sym-1617091"></a>

## boost::asio::detail::awaitable_frame_base::initial_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 111 · function

```
auto boost::asio::detail::awaitable_frame_base::initial_suspend()
```

Возвращает результат suspend_always без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает suspend_always()
```

<a id="sym-1617092"></a>

## boost::asio::detail::awaitable_frame_base::final_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 117 · function

```
auto boost::asio::detail::awaitable_frame_base::final_suspend()
```

AST · строки 117–139

```
119 Операция — struct result { awaitable_frame_base* this_; bool await_ready() const noexcept { return false; } void await_suspend(coroutine_handle<void>) noexcept { this->this_->pop_frame(); } void await_resume() const noexcept { } }
138 Возвращает result{this}
```

<a id="sym-1617093"></a>

## boost::asio::detail::awaitable_frame_base::final_suspend::result::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 123 · function

```
bool boost::asio::detail::awaitable_frame_base::final_suspend::result::await_ready() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 123–126

```
125 Возвращает false
```

<a id="sym-1617094"></a>

## boost::asio::detail::awaitable_frame_base::final_suspend::result::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 128 · function

```
void boost::asio::detail::awaitable_frame_base::final_suspend::result::await_suspend(coroutine_handle<void>)
```

Передаёт управление this->this_->pop_frame без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает this->this_->pop_frame()
```

<a id="sym-1617095"></a>

## boost::asio::detail::awaitable_frame_base::final_suspend::result::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 133 · function

```
void boost::asio::detail::awaitable_frame_base::final_suspend::result::await_resume() const
```

AST · строки 133–135

```
134 Пустое тело функции.
```

<a id="sym-1617096"></a>

## boost::asio::detail::awaitable_frame_base::set_disposition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 142 · function

```
void boost::asio::detail::awaitable_frame_base::set_disposition(Disposition && d)
```

AST · строки 142–145

```
144 Записывает в pending_exception_ значение (to_exception_ptr)(static_cast<Disposition&&>(d))
```

<a id="sym-1617097"></a>

## boost::asio::detail::awaitable_frame_base::unhandled_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 147 · function

```
void boost::asio::detail::awaitable_frame_base::unhandled_exception()
```

AST · строки 147–150

```
149 Вызывает set_disposition(std::current_exception())
```

<a id="sym-1617098"></a>

## boost::asio::detail::awaitable_frame_base::rethrow_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 152 · function

```
void boost::asio::detail::awaitable_frame_base::rethrow_exception()
```

AST · строки 152–159

```
154 Если (pending_exception_)
156   Объявляет — std::exception_ptr ex = std::exchange(pending_exception_, nullptr);
157   Вызывает std::rethrow_exception(ex)
```

<a id="sym-1617099"></a>

## boost::asio::detail::awaitable_frame_base::clear_cancellation_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 161 · function

```
void boost::asio::detail::awaitable_frame_base::clear_cancellation_slot()
```

AST · строки 161–164

```
163 Вызывает this->attached_thread_->entry_point()->cancellation_state_.slot().clear()
```

<a id="sym-1617100"></a>

## boost::asio::detail::awaitable_frame_base::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 167 · function

```
auto boost::asio::detail::awaitable_frame_base::await_transform(awaitable<T,Executor> a) const
```

AST · строки 167–173

```
169 Если (attached_thread_->entry_point()->throw_if_cancelled_)
170   Если (!!attached_thread_->get_cancellation_state().cancelled())
171     Вызывает throw_error(boost::asio::error::operation_aborted, "co_await")
172 Возвращает a
```

<a id="sym-1617101"></a>

## boost::asio::detail::awaitable_frame_base::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 176 · function

```
auto boost::asio::detail::awaitable_frame_base::await_transform(Op && op,constraint_t<is_async_operation<Op>::value>=0,detail::source_location location=detail::source_location::current ())
```

Границы Ctags с фрагментами · строки 176–198

```
185 Если (attached_thread_->entry_point()->throw_if_cancelled_)
186   Если (!!attached_thread_->get_cancellation_state().cancelled())
187     Вызывает throw_error(boost::asio::error::operation_aborted, "co_await")
189 Возвращает awaitable_async_op< completion_signature_of_t<Op>, decay_t<Op>, Executor>{ std::forward<Op>(op), this #if defined(BOOST_ASIO_ENABLE_HANDLER_TRACKING) # if defined(BOOST_ASIO_HAS_SOURCE_LOCATION) , location # endif // defined(BOOST_ASIO_HAS_SOURCE_LOCATION) #endif // defined(BOOST_ASIO_ENABLE_HANDLER_TRACKING) }
```

<a id="sym-1617102"></a>

## boost::asio::detail::awaitable_frame_base::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 202 · function

```
auto boost::asio::detail::awaitable_frame_base::await_transform(this_coro::executor_t)
```

AST · строки 202–224

```
204 Операция — struct result { awaitable_frame_base* this_; bool await_ready() const noexcept { return true; } void await_suspend(coroutine_handle<void>) noexcept { } auto await_resume() const noexcept { return this_->attached_thread_->get_executor(); } }
223 Возвращает result{this}
```

<a id="sym-1617103"></a>

## boost::asio::detail::awaitable_frame_base::await_transform::result::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 208 · function

```
bool boost::asio::detail::awaitable_frame_base::await_transform::result::await_ready() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 208–211

```
210 Возвращает true
```

<a id="sym-1617104"></a>

## boost::asio::detail::awaitable_frame_base::await_transform::result::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 213 · function

```
void boost::asio::detail::awaitable_frame_base::await_transform::result::await_suspend(coroutine_handle<void>)
```

AST · строки 213–215

```
214 Пустое тело функции.
```

<a id="sym-1617105"></a>

## boost::asio::detail::awaitable_frame_base::await_transform::result::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 217 · function

```
auto boost::asio::detail::awaitable_frame_base::await_transform::result::await_resume() const
```

Возвращает результат this_->attached_thread_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает this_->attached_thread_->get_executor()
```

<a id="sym-1617106"></a>

## boost::asio::detail::awaitable_frame_base::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 228 · function

```
auto boost::asio::detail::awaitable_frame_base::await_transform(this_coro::cancellation_state_t)
```

AST · строки 228–250

```
230 Операция — struct result { awaitable_frame_base* this_; bool await_ready() const noexcept { return true; } void await_suspend(coroutine_handle<void>) noexcept { } auto await_resume() const noexcept { return this_->attached_thread_->get_cancellation_state(); } }
249 Возвращает result{this}
```

<a id="sym-1617107"></a>

## boost::asio::detail::awaitable_frame_base::await_transform::result::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 234 · function

```
bool boost::asio::detail::awaitable_frame_base::await_transform::result::await_ready() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 234–237

```
236 Возвращает true
```

<a id="sym-1617108"></a>

## boost::asio::detail::awaitable_frame_base::await_transform::result::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 239 · function

```
void boost::asio::detail::awaitable_frame_base::await_transform::result::await_suspend(coroutine_handle<void>)
```

AST · строки 239–241

```
240 Пустое тело функции.
```

<a id="sym-1617109"></a>

## boost::asio::detail::awaitable_frame_base::await_transform::result::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 243 · function

```
auto boost::asio::detail::awaitable_frame_base::await_transform::result::await_resume() const
```

Возвращает результат this_->attached_thread_->get_cancellation_state без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–246

```
245 Возвращает this_->attached_thread_->get_cancellation_state()
```

<a id="sym-1617110"></a>

## boost::asio::detail::awaitable_frame_base::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 253 · function

```
auto boost::asio::detail::awaitable_frame_base::await_transform(this_coro::reset_cancellation_state_0_t)
```

AST · строки 253–275

```
255 Операция — struct result { awaitable_frame_base* this_; bool await_ready() const noexcept { return true; } void await_suspend(coroutine_handle<void>) noexcept { } auto await_resume() const { return this_->attached_thread_->reset_cancellation_state(); } }
274 Возвращает result{this}
```

<a id="sym-1617111"></a>

## boost::asio::detail::awaitable_frame_base::await_transform::result::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 259 · function

```
bool boost::asio::detail::awaitable_frame_base::await_transform::result::await_ready() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 259–262

```
261 Возвращает true
```

<a id="sym-1617112"></a>

## boost::asio::detail::awaitable_frame_base::await_transform::result::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 264 · function

```
void boost::asio::detail::awaitable_frame_base::await_transform::result::await_suspend(coroutine_handle<void>)
```

AST · строки 264–266

```
265 Пустое тело функции.
```

<a id="sym-1617113"></a>

## boost::asio::detail::awaitable_frame_base::await_transform::result::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 268 · function

```
auto boost::asio::detail::awaitable_frame_base::await_transform::result::await_resume() const
```

Возвращает результат this_->attached_thread_->reset_cancellation_state без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–271

```
270 Возвращает this_->attached_thread_->reset_cancellation_state()
```

<a id="sym-1617114"></a>

## boost::asio::detail::awaitable_frame_base::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 279 · function

```
auto boost::asio::detail::awaitable_frame_base::await_transform(this_coro::reset_cancellation_state_1_t<Filter> reset)
```

AST · строки 279–304

```
282 Операция — struct result { awaitable_frame_base* this_; Filter filter_; bool await_ready() const noexcept { return true; } void await_suspend(coroutine_handle<void>) noexcept { } auto await_resume() { return this_->attached_thread_->reset_cancellation_state( static_cast<Filter&&>(filter_)); } }
303 Возвращает result{this, static_cast<Filter&&>(reset.filter)}
```

<a id="sym-1617115"></a>

## boost::asio::detail::awaitable_frame_base::await_transform::result::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 287 · function

```
bool boost::asio::detail::awaitable_frame_base::await_transform::result::await_ready() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 287–290

```
289 Возвращает true
```

<a id="sym-1617116"></a>

## boost::asio::detail::awaitable_frame_base::await_transform::result::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 292 · function

```
void boost::asio::detail::awaitable_frame_base::await_transform::result::await_suspend(coroutine_handle<void>)
```

AST · строки 292–294

```
293 Пустое тело функции.
```

<a id="sym-1617117"></a>

## boost::asio::detail::awaitable_frame_base::await_transform::result::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 296 · function

```
auto boost::asio::detail::awaitable_frame_base::await_transform::result::await_resume()
```

AST · строки 296–300

```
298 Возвращает this_->attached_thread_->reset_cancellation_state( static_cast<Filter&&>(filter_))
```

<a id="sym-1617118"></a>

## boost::asio::detail::awaitable_frame_base::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 308 · function

```
auto boost::asio::detail::awaitable_frame_base::await_transform(this_coro::reset_cancellation_state_2_t<InFilter,OutFilter> reset)
```

AST · строки 308–338

```
312 Операция — struct result { awaitable_frame_base* this_; InFilter in_filter_; OutFilter out_filter_; bool await_ready() const noexcept { return true; } void await_suspend(coroutine_handle<void>) noexcept { } auto await_resume() { return this_->attached_thread_->reset_cancellation_state( static_cast<InFilter&&>(in_filter_), static_cast<OutFilter&&>(out_filter_)); } }
335 Возвращает result{this, static_cast<InFilter&&>(reset.in_filter), static_cast<OutFilter&&>(reset.out_filter)}
```

<a id="sym-1617119"></a>

## boost::asio::detail::awaitable_frame_base::await_transform::result::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 318 · function

```
bool boost::asio::detail::awaitable_frame_base::await_transform::result::await_ready() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 318–321

```
320 Возвращает true
```

<a id="sym-1617120"></a>

## boost::asio::detail::awaitable_frame_base::await_transform::result::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 323 · function

```
void boost::asio::detail::awaitable_frame_base::await_transform::result::await_suspend(coroutine_handle<void>)
```

AST · строки 323–325

```
324 Пустое тело функции.
```

<a id="sym-1617121"></a>

## boost::asio::detail::awaitable_frame_base::await_transform::result::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 327 · function

```
auto boost::asio::detail::awaitable_frame_base::await_transform::result::await_resume()
```

AST · строки 327–332

```
329 Возвращает this_->attached_thread_->reset_cancellation_state( static_cast<InFilter&&>(in_filter_), static_cast<OutFilter&&>(out_filter_))
```

<a id="sym-1617122"></a>

## boost::asio::detail::awaitable_frame_base::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 342 · function

```
auto boost::asio::detail::awaitable_frame_base::await_transform(this_coro::throw_if_cancelled_0_t)
```

AST · строки 342–365

```
345 Операция — struct result { awaitable_frame_base* this_; bool await_ready() const noexcept { return true; } void await_suspend(coroutine_handle<void>) noexcept { } auto await_resume() { return this_->attached_thread_->throw_if_cancelled(); } }
364 Возвращает result{this}
```

<a id="sym-1617123"></a>

## boost::asio::detail::awaitable_frame_base::await_transform::result::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 349 · function

```
bool boost::asio::detail::awaitable_frame_base::await_transform::result::await_ready() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 349–352

```
351 Возвращает true
```

<a id="sym-1617124"></a>

## boost::asio::detail::awaitable_frame_base::await_transform::result::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 354 · function

```
void boost::asio::detail::awaitable_frame_base::await_transform::result::await_suspend(coroutine_handle<void>)
```

AST · строки 354–356

```
355 Пустое тело функции.
```

<a id="sym-1617125"></a>

## boost::asio::detail::awaitable_frame_base::await_transform::result::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 358 · function

```
auto boost::asio::detail::awaitable_frame_base::await_transform::result::await_resume()
```

Возвращает результат this_->attached_thread_->throw_if_cancelled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–361

```
360 Возвращает this_->attached_thread_->throw_if_cancelled()
```

<a id="sym-1617126"></a>

## boost::asio::detail::awaitable_frame_base::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 369 · function

```
auto boost::asio::detail::awaitable_frame_base::await_transform(this_coro::throw_if_cancelled_1_t throw_if_cancelled)
```

AST · строки 369–393

```
372 Операция — struct result { awaitable_frame_base* this_; bool value_; bool await_ready() const noexcept { return true; } void await_suspend(coroutine_handle<void>) noexcept { } auto await_resume() { this_->attached_thread_->throw_if_cancelled(value_); } }
392 Возвращает result{this, throw_if_cancelled.value}
```

<a id="sym-1617127"></a>

## boost::asio::detail::awaitable_frame_base::await_transform::result::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 377 · function

```
bool boost::asio::detail::awaitable_frame_base::await_transform::result::await_ready() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 377–380

```
379 Возвращает true
```

<a id="sym-1617128"></a>

## boost::asio::detail::awaitable_frame_base::await_transform::result::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 382 · function

```
void boost::asio::detail::awaitable_frame_base::await_transform::result::await_suspend(coroutine_handle<void>)
```

AST · строки 382–384

```
383 Пустое тело функции.
```

<a id="sym-1617129"></a>

## boost::asio::detail::awaitable_frame_base::await_transform::result::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 386 · function

```
auto boost::asio::detail::awaitable_frame_base::await_transform::result::await_resume()
```

Передаёт управление this_->attached_thread_->throw_if_cancelled с аргументами value_. Сам вызов записан как отдельная инструкция.

AST · строки 386–389

```
388 Вызывает this_->attached_thread_->throw_if_cancelled(value_)
```

<a id="sym-1617130"></a>

## boost::asio::detail::awaitable_frame_base::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 400 · function

```
auto boost::asio::detail::awaitable_frame_base::await_transform(Function f,enable_if_t<is_convertible<result_of_t<Function (awaitable_frame_base *)>,awaitable_thread<Executor> * >::value> * =nullptr)
```

AST · строки 400–434

```
408 Операция — struct result { Function function_; awaitable_frame_base* this_; bool await_ready() const noexcept { return false; } void await_suspend(coroutine_handle<void>) noexcept { this_->after_suspend( [](void* arg) { result* r = static_cast<result*>(arg); r->function_(r->this_); }, this); } void await_resume() const noexcept { } }
433 Возвращает result{std::move(f), this}
```

<a id="sym-1617131"></a>

## boost::asio::detail::awaitable_frame_base::await_transform::result::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 413 · function

```
bool boost::asio::detail::awaitable_frame_base::await_transform::result::await_ready() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 413–416

```
415 Возвращает false
```

<a id="sym-1617132"></a>

## boost::asio::detail::awaitable_frame_base::await_transform::result::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 418 · function

```
void boost::asio::detail::awaitable_frame_base::await_transform::result::await_suspend(coroutine_handle<void>)
```

AST · строки 418–426

```
420 Вызывает this_->after_suspend( [](void* arg) { result* r = static_cast<result*>(arg); r->function_(r->this_); }, this)
```

<a id="sym-1617133"></a>

## boost::asio::detail::awaitable_frame_base::await_transform::result::await_suspend::__anon6b246c060102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 422 · function

```
boost::asio::detail::awaitable_frame_base::await_transform::result::await_suspend::__anon6b246c060102(void* arg)
```

Лямбда AST · строки 422–425

```
421 Захват лямбды — []
423 Объявляет — result* r = static_cast<result*>(arg);
424 Вызывает r->function_(r->this_)
```

<a id="sym-1617134"></a>

## boost::asio::detail::awaitable_frame_base::await_transform::result::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 428 · function

```
void boost::asio::detail::awaitable_frame_base::await_transform::result::await_resume() const
```

AST · строки 428–430

```
429 Пустое тело функции.
```

<a id="sym-1617135"></a>

## boost::asio::detail::awaitable_frame_base::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 437 · function

```
auto boost::asio::detail::awaitable_frame_base::await_transform(detail::awaitable_thread_has_context_switched)
```

AST · строки 437–459

```
439 Операция — struct result { awaitable_frame_base* this_; bool await_ready() const noexcept { return true; } void await_suspend(coroutine_handle<void>) noexcept { } bool& await_resume() const noexcept { return this_->attached_thread_->entry_point()->has_context_switched_; } }
458 Возвращает result{this}
```

<a id="sym-1617136"></a>

## boost::asio::detail::awaitable_frame_base::await_transform::result::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 443 · function

```
bool boost::asio::detail::awaitable_frame_base::await_transform::result::await_ready() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 443–446

```
445 Возвращает true
```

<a id="sym-1617137"></a>

## boost::asio::detail::awaitable_frame_base::await_transform::result::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 448 · function

```
void boost::asio::detail::awaitable_frame_base::await_transform::result::await_suspend(coroutine_handle<void>)
```

AST · строки 448–450

```
449 Пустое тело функции.
```

<a id="sym-1617138"></a>

## boost::asio::detail::awaitable_frame_base::await_transform::result::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 452 · function

```
bool & boost::asio::detail::awaitable_frame_base::await_transform::result::await_resume() const
```

Границы Ctags · строки 452–455

```
454 Возвращает this_->attached_thread_->entry_point()->has_context_switched_
```

<a id="sym-1617139"></a>

## boost::asio::detail::awaitable_frame_base::attach_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 461 · function

```
void boost::asio::detail::awaitable_frame_base::attach_thread(awaitable_thread<Executor> * handler)
```

Выполняет присваивание attached_thread_ из handler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 461–464

```
463 Записывает в attached_thread_ значение handler
```

<a id="sym-1617140"></a>

## boost::asio::detail::awaitable_frame_base::detach_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 466 · function

```
awaitable_thread<Executor> * boost::asio::detail::awaitable_frame_base::detach_thread()
```

AST · строки 466–470

```
468 Записывает в attached_thread_->entry_point()->has_context_switched_ значение true
469 Возвращает std::exchange(attached_thread_, nullptr)
```

<a id="sym-1617141"></a>

## boost::asio::detail::awaitable_frame_base::push_frame

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 472 · function

```
void boost::asio::detail::awaitable_frame_base::push_frame(awaitable_frame_base<Executor> * caller)
```

AST · строки 472–478

```
474 Записывает в caller_ значение caller
475 Записывает в attached_thread_ значение caller_->attached_thread_
476 Записывает в attached_thread_->entry_point()->top_of_stack_ значение this
477 Записывает в caller_->attached_thread_ значение nullptr
```

<a id="sym-1617142"></a>

## boost::asio::detail::awaitable_frame_base::pop_frame

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 480 · function

```
void boost::asio::detail::awaitable_frame_base::pop_frame()
```

AST · строки 480–487

```
482 Если (caller_)
483   Записывает в caller_->attached_thread_ значение attached_thread_
484 Записывает в attached_thread_->entry_point()->top_of_stack_ значение caller_
485 Записывает в attached_thread_ значение nullptr
486 Записывает в caller_ значение nullptr
```

<a id="sym-1617143"></a>

## boost::asio::detail::awaitable_frame_base::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 495 · function

```
void boost::asio::detail::awaitable_frame_base::resume()
```

AST · строки 495–502

```
497 Объявляет — resume_context context;
498 Записывает в resume_context_ значение &context
499 Вызывает coro_.resume()
500 Если (context.after_suspend_fn_)
501   Вызывает context.after_suspend_fn_(context.after_suspend_arg_)
```

<a id="sym-1617144"></a>

## boost::asio::detail::awaitable_frame_base::after_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 504 · function

```
void boost::asio::detail::awaitable_frame_base::after_suspend(void (* fn)(void *),void * arg)
```

AST · строки 504–508

```
506 Записывает в resume_context_->after_suspend_fn_ значение fn
507 Записывает в resume_context_->after_suspend_arg_ значение arg
```

<a id="sym-1617145"></a>

## boost::asio::detail::awaitable_frame_base::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 510 · function

```
void boost::asio::detail::awaitable_frame_base::destroy()
```

Передаёт управление coro_.destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 510–513

```
512 Вызывает coro_.destroy()
```

<a id="sym-1617146"></a>

## boost::asio::detail::awaitable_frame::awaitable_frame

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 528 · function

```
boost::asio::detail::awaitable_frame::awaitable_frame()
```

AST · строки 528–530

```
529 Пустое тело функции.
```

<a id="sym-1617147"></a>

## boost::asio::detail::awaitable_frame::awaitable_frame

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 532 · function

```
boost::asio::detail::awaitable_frame::awaitable_frame(awaitable_frame && other)
```

AST · строки 532–535

```
533 Инициализирует — : awaitable_frame_base<Executor>(std::move(other))
534 Пустое тело функции.
```

<a id="sym-1617148"></a>

## boost::asio::detail::awaitable_frame::~awaitable_frame

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 537 · function

```
boost::asio::detail::awaitable_frame::~awaitable_frame()
```

AST · строки 537–541

```
539 Если (has_result_)
540   Вызывает std::launder(static_cast<T*>(static_cast<void*>(result_)))->~T()
```

<a id="sym-1617149"></a>

## boost::asio::detail::awaitable_frame::get_return_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 543 · function

```
awaitable<T,Executor> boost::asio::detail::awaitable_frame::get_return_object()
```

AST · строки 543–547

```
545 Записывает в this->coro_ значение coroutine_handle<awaitable_frame>::from_promise(*this)
546 Возвращает awaitable<T, Executor>(this)
```

<a id="sym-1617150"></a>

## boost::asio::detail::awaitable_frame::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 550 · function

```
void boost::asio::detail::awaitable_frame::return_value(U && u)
```

AST · строки 550–554

```
552 Операция — new (&result_) T(std::forward<U>(u))
553 Записывает в has_result_ значение true
```

<a id="sym-1617151"></a>

## boost::asio::detail::awaitable_frame::return_values

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 557 · function

```
void boost::asio::detail::awaitable_frame::return_values(Us &&...us)
```

AST · строки 557–560

```
559 Вызывает this->return_value(std::forward_as_tuple(std::forward<Us>(us)...))
```

<a id="sym-1617152"></a>

## boost::asio::detail::awaitable_frame::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 562 · function

```
T boost::asio::detail::awaitable_frame::get()
```

AST · строки 562–568

```
564 Записывает в this->caller_ значение nullptr
565 Вызывает this->rethrow_exception()
566 Возвращает std::move(*std::launder( static_cast<T*>(static_cast<void*>(result_))))
```

<a id="sym-1617153"></a>

## boost::asio::detail::awaitable_frame::get_return_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 580 · function

```
awaitable<void,Executor> boost::asio::detail::awaitable_frame::get_return_object()
```

AST · строки 580–584

```
582 Записывает в this->coro_ значение coroutine_handle<awaitable_frame>::from_promise(*this)
583 Возвращает awaitable<void, Executor>(this)
```

<a id="sym-1617154"></a>

## boost::asio::detail::awaitable_frame::return_void

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 586 · function

```
void boost::asio::detail::awaitable_frame::return_void()
```

AST · строки 586–588

```
587 Пустое тело функции.
```

<a id="sym-1617155"></a>

## boost::asio::detail::awaitable_frame::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 590 · function

```
void boost::asio::detail::awaitable_frame::get()
```

AST · строки 590–594

```
592 Записывает в this->caller_ значение nullptr
593 Вызывает this->rethrow_exception()
```

<a id="sym-1617156"></a>

## boost::asio::detail::awaitable_frame::awaitable_frame

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 604 · function

```
boost::asio::detail::awaitable_frame::awaitable_frame()
```

AST · строки 604–610

```
605 Инициализирует — : top_of_stack_(0), has_executor_(false), has_context_switched_(false), throw_if_cancelled_(true)
609 Пустое тело функции.
```

<a id="sym-1617157"></a>

## boost::asio::detail::awaitable_frame::~awaitable_frame

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 612 · function

```
boost::asio::detail::awaitable_frame::~awaitable_frame()
```

AST · строки 612–616

```
614 Если (has_executor_)
615   Вызывает u_.executor_.~Executor()
```

<a id="sym-1617158"></a>

## boost::asio::detail::awaitable_frame::get_return_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 618 · function

```
awaitable<awaitable_thread_entry_point,Executor> boost::asio::detail::awaitable_frame::get_return_object()
```

AST · строки 618–622

```
620 Записывает в this->coro_ значение coroutine_handle<awaitable_frame>::from_promise(*this)
621 Возвращает awaitable<awaitable_thread_entry_point, Executor>(this)
```

<a id="sym-1617159"></a>

## boost::asio::detail::awaitable_frame::return_void

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 624 · function

```
void boost::asio::detail::awaitable_frame::return_void()
```

AST · строки 624–626

```
625 Пустое тело функции.
```

<a id="sym-1617160"></a>

## boost::asio::detail::awaitable_frame::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 628 · function

```
void boost::asio::detail::awaitable_frame::get()
```

AST · строки 628–632

```
630 Записывает в this->caller_ значение nullptr
631 Вызывает this->rethrow_exception()
```

<a id="sym-1617161"></a>

## boost::asio::detail::awaitable_frame::u::u

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 643 · function

```
boost::asio::detail::awaitable_frame::u::u()
```

AST · строки 643–643

```
643 Пустое тело функции.
```

<a id="sym-1617162"></a>

## boost::asio::detail::awaitable_frame::u::~u

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 644 · function

```
boost::asio::detail::awaitable_frame::u::~u()
```

AST · строки 644–644

```
644 Пустое тело функции.
```

<a id="sym-1617163"></a>

## boost::asio::detail::awaitable_thread::awaitable_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 665 · function

```
boost::asio::detail::awaitable_thread::awaitable_thread(awaitable<awaitable_thread_entry_point,Executor> p,const Executor & ex,cancellation_slot parent_cancel_slot,cancellation_state cancel_state)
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

<a id="sym-1617164"></a>

## boost::asio::detail::awaitable_thread::awaitable_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 678 · function

```
boost::asio::detail::awaitable_thread::awaitable_thread(awaitable_thread && other)
```

AST · строки 678–681

```
679 Инициализирует — : bottom_of_stack_(std::move(other.bottom_of_stack_))
680 Пустое тело функции.
```

<a id="sym-1617165"></a>

## boost::asio::detail::awaitable_thread::~awaitable_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 685 · function

```
boost::asio::detail::awaitable_thread::~awaitable_thread()
```

AST · строки 685–698

```
687 Если (bottom_of_stack_.valid())
690   Объявляет — auto* bottom_frame = bottom_of_stack_.frame_;
691   Вызывает (post)(bottom_frame->u_.executor_, [a = std::move(bottom_of_stack_)]() mutable { (void)awaitable<awaitable_thread_entry_point, Executor>( std::move(a)); })
```

<a id="sym-1617166"></a>

## boost::asio::detail::awaitable_thread::~awaitable_thread::__anon6b246c060202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 693 · function

```
boost::asio::detail::awaitable_thread::~awaitable_thread::__anon6b246c060202()
```

Лямбда AST · строки 693–696

```
692 Захват лямбды — [a = std::move(bottom_of_stack_)]
694 Операция — (void)awaitable<awaitable_thread_entry_point, Executor>( std::move(a))
```

<a id="sym-1617167"></a>

## boost::asio::detail::awaitable_thread::entry_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 700 · function

```
awaitable_frame<awaitable_thread_entry_point,Executor> * boost::asio::detail::awaitable_thread::entry_point()
```

AST · строки 700–703

```
702 Возвращает bottom_of_stack_.frame_
```

<a id="sym-1617168"></a>

## boost::asio::detail::awaitable_thread::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 705 · function

```
executor_type boost::asio::detail::awaitable_thread::get_executor() const
```

AST · строки 705–708

```
707 Возвращает bottom_of_stack_.frame_->u_.executor_
```

<a id="sym-1617169"></a>

## boost::asio::detail::awaitable_thread::get_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 710 · function

```
cancellation_state boost::asio::detail::awaitable_thread::get_cancellation_state() const
```

AST · строки 710–713

```
712 Возвращает bottom_of_stack_.frame_->cancellation_state_
```

<a id="sym-1617170"></a>

## boost::asio::detail::awaitable_thread::reset_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 715 · function

```
void boost::asio::detail::awaitable_thread::reset_cancellation_state()
```

AST · строки 715–719

```
717 Записывает в bottom_of_stack_.frame_->cancellation_state_ значение cancellation_state(bottom_of_stack_.frame_->parent_cancellation_slot_)
```

<a id="sym-1617171"></a>

## boost::asio::detail::awaitable_thread::reset_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 722 · function

```
void boost::asio::detail::awaitable_thread::reset_cancellation_state(Filter && filter)
```

AST · строки 722–727

```
724 Записывает в bottom_of_stack_.frame_->cancellation_state_ значение cancellation_state(bottom_of_stack_.frame_->parent_cancellation_slot_, static_cast<Filter&&>(filter))
```

<a id="sym-1617172"></a>

## boost::asio::detail::awaitable_thread::reset_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 730 · function

```
void boost::asio::detail::awaitable_thread::reset_cancellation_state(InFilter && in_filter,OutFilter && out_filter)
```

AST · строки 730–737

```
733 Записывает в bottom_of_stack_.frame_->cancellation_state_ значение cancellation_state(bottom_of_stack_.frame_->parent_cancellation_slot_, static_cast<InFilter&&>(in_filter), static_cast<OutFilter&&>(out_filter))
```

<a id="sym-1617173"></a>

## boost::asio::detail::awaitable_thread::throw_if_cancelled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 739 · function

```
bool boost::asio::detail::awaitable_thread::throw_if_cancelled() const
```

AST · строки 739–742

```
741 Возвращает bottom_of_stack_.frame_->throw_if_cancelled_
```

<a id="sym-1617174"></a>

## boost::asio::detail::awaitable_thread::throw_if_cancelled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 744 · function

```
void boost::asio::detail::awaitable_thread::throw_if_cancelled(bool value)
```

Выполняет присваивание bottom_of_stack_.frame_->throw_if_cancelled_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 744–747

```
746 Записывает в bottom_of_stack_.frame_->throw_if_cancelled_ значение value
```

<a id="sym-1617175"></a>

## boost::asio::detail::awaitable_thread::get_cancellation_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 749 · function

```
cancellation_slot_type boost::asio::detail::awaitable_thread::get_cancellation_slot() const
```

Возвращает результат bottom_of_stack_.frame_->cancellation_state_.slot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 749–752

```
751 Возвращает bottom_of_stack_.frame_->cancellation_state_.slot()
```

<a id="sym-1617176"></a>

## boost::asio::detail::awaitable_thread::launch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 755 · function

```
void boost::asio::detail::awaitable_thread::launch()
```

AST · строки 755–759

```
757 Вызывает bottom_of_stack_.frame_->top_of_stack_->attach_thread(this)
758 Вызывает pump()
```

<a id="sym-1617177"></a>

## boost::asio::detail::awaitable_thread::pump

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 766 · function

```
void boost::asio::detail::awaitable_thread::pump()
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

<a id="sym-1617178"></a>

## boost::asio::detail::awaitable_async_op_handler::awaitable_async_op_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 793 · function

```
boost::asio::detail::awaitable_async_op_handler::awaitable_async_op_handler(awaitable_thread<Executor> * h,result_type &)
```

AST · строки 793–797

```
795 Инициализирует — : awaitable_thread<Executor>(std::move(*h))
796 Пустое тело функции.
```

<a id="sym-1617179"></a>

## boost::asio::detail::awaitable_async_op_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 799 · function

```
void boost::asio::detail::awaitable_async_op_handler::operator ()()
```

AST · строки 799–804

```
801 Вызывает this->entry_point()->top_of_stack_->attach_thread(this)
802 Вызывает this->entry_point()->top_of_stack_->clear_cancellation_slot()
803 Вызывает this->pump()
```

<a id="sym-1617180"></a>

## boost::asio::detail::awaitable_async_op_handler::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 806 · function

```
void boost::asio::detail::awaitable_async_op_handler::resume(result_type &)
```

AST · строки 806–808

```
807 Пустое тело функции.
```

<a id="sym-1617181"></a>

## boost::asio::detail::awaitable_async_op_handler::awaitable_async_op_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 819 · function

```
boost::asio::detail::awaitable_async_op_handler::awaitable_async_op_handler(awaitable_thread<Executor> * h,result_type & result)
```

AST · строки 819–824

```
821 Инициализирует — : awaitable_thread<Executor>(std::move(*h)), result_(result)
823 Пустое тело функции.
```

<a id="sym-1617182"></a>

## boost::asio::detail::awaitable_async_op_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 826 · function

```
void boost::asio::detail::awaitable_async_op_handler::operator ()(T result)
```

AST · строки 826–832

```
828 Записывает в result_ значение detail::addressof(result)
829 Вызывает this->entry_point()->top_of_stack_->attach_thread(this)
830 Вызывает this->entry_point()->top_of_stack_->clear_cancellation_slot()
831 Вызывает this->pump()
```

<a id="sym-1617183"></a>

## boost::asio::detail::awaitable_async_op_handler::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 834 · function

```
T boost::asio::detail::awaitable_async_op_handler::resume(result_type & result)
```

Возвращает результат std::move с аргументами *result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 834–837

```
836 Возвращает std::move(*result)
```

<a id="sym-1617184"></a>

## boost::asio::detail::awaitable_async_op_handler::awaitable_async_op_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 851 · function

```
boost::asio::detail::awaitable_async_op_handler::awaitable_async_op_handler(awaitable_thread<Executor> * h,result_type & result)
```

AST · строки 851–856

```
853 Инициализирует — : awaitable_thread<Executor>(std::move(*h)), result_(result)
855 Пустое тело функции.
```

<a id="sym-1617185"></a>

## boost::asio::detail::awaitable_async_op_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 858 · function

```
void boost::asio::detail::awaitable_async_op_handler::operator ()(Disposition d)
```

AST · строки 858–864

```
860 Записывает в result_ значение detail::addressof(d)
861 Вызывает this->entry_point()->top_of_stack_->attach_thread(this)
862 Вызывает this->entry_point()->top_of_stack_->clear_cancellation_slot()
863 Вызывает this->pump()
```

<a id="sym-1617186"></a>

## boost::asio::detail::awaitable_async_op_handler::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 866 · function

```
void boost::asio::detail::awaitable_async_op_handler::resume(result_type & result)
```

AST · строки 866–873

```
868 Если (*result != no_error)
870   Объявляет — Disposition d = std::exchange(*result, Disposition());
871   Вызывает boost::asio::throw_exception(static_cast<Disposition&&>(d))
```

<a id="sym-1617187"></a>

## boost::asio::detail::awaitable_async_op_handler::awaitable_async_op_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 891 · function

```
boost::asio::detail::awaitable_async_op_handler::awaitable_async_op_handler(awaitable_thread<Executor> * h,result_type & result)
```

AST · строки 891–896

```
893 Инициализирует — : awaitable_thread<Executor>(std::move(*h)), result_(result)
895 Пустое тело функции.
```

<a id="sym-1617188"></a>

## boost::asio::detail::awaitable_async_op_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 898 · function

```
void boost::asio::detail::awaitable_async_op_handler::operator ()(Disposition d,T value)
```

AST · строки 898–905

```
900 Записывает в result_.disposition_ значение detail::addressof(d)
901 Записывает в result_.value_ значение detail::addressof(value)
902 Вызывает this->entry_point()->top_of_stack_->attach_thread(this)
903 Вызывает this->entry_point()->top_of_stack_->clear_cancellation_slot()
904 Вызывает this->pump()
```

<a id="sym-1617189"></a>

## boost::asio::detail::awaitable_async_op_handler::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 907 · function

```
T boost::asio::detail::awaitable_async_op_handler::resume(result_type & result)
```

AST · строки 907–915

```
909 Если (*result.disposition_ != no_error)
911   Объявляет — Disposition d = std::exchange(*result.disposition_, Disposition());
912   Вызывает boost::asio::throw_exception(static_cast<Disposition&&>(d))
914 Возвращает std::move(*result.value_)
```

<a id="sym-1617190"></a>

## boost::asio::detail::awaitable_async_op_handler::awaitable_async_op_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 929 · function

```
boost::asio::detail::awaitable_async_op_handler::awaitable_async_op_handler(awaitable_thread<Executor> * h,result_type & result)
```

AST · строки 929–934

```
931 Инициализирует — : awaitable_thread<Executor>(std::move(*h)), result_(result)
933 Пустое тело функции.
```

<a id="sym-1617191"></a>

## boost::asio::detail::awaitable_async_op_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 937 · function

```
void boost::asio::detail::awaitable_async_op_handler::operator ()(Args &&...args)
```

AST · строки 937–944

```
939 Объявляет — std::tuple<T, Ts...> result(std::forward<Args>(args)...);
940 Записывает в result_ значение detail::addressof(result)
941 Вызывает this->entry_point()->top_of_stack_->attach_thread(this)
942 Вызывает this->entry_point()->top_of_stack_->clear_cancellation_slot()
943 Вызывает this->pump()
```

<a id="sym-1617192"></a>

## boost::asio::detail::awaitable_async_op_handler::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 946 · function

```
std::tuple<T,Ts...> boost::asio::detail::awaitable_async_op_handler::resume(result_type & result)
```

Возвращает результат std::move с аргументами *result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 946–949

```
948 Возвращает std::move(*result)
```

<a id="sym-1617193"></a>

## boost::asio::detail::awaitable_async_op_handler::awaitable_async_op_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 967 · function

```
boost::asio::detail::awaitable_async_op_handler::awaitable_async_op_handler(awaitable_thread<Executor> * h,result_type & result)
```

AST · строки 967–972

```
969 Инициализирует — : awaitable_thread<Executor>(std::move(*h)), result_(result)
971 Пустое тело функции.
```

<a id="sym-1617194"></a>

## boost::asio::detail::awaitable_async_op_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 975 · function

```
void boost::asio::detail::awaitable_async_op_handler::operator ()(Disposition d,Args &&...args)
```

AST · строки 975–983

```
977 Записывает в result_.disposition_ значение detail::addressof(d)
978 Объявляет — std::tuple<Ts...> value(std::forward<Args>(args)...);
979 Записывает в result_.value_ значение detail::addressof(value)
980 Вызывает this->entry_point()->top_of_stack_->attach_thread(this)
981 Вызывает this->entry_point()->top_of_stack_->clear_cancellation_slot()
982 Вызывает this->pump()
```

<a id="sym-1617195"></a>

## boost::asio::detail::awaitable_async_op_handler::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 985 · function

```
std::tuple<Ts...> boost::asio::detail::awaitable_async_op_handler::resume(result_type & result)
```

AST · строки 985–993

```
987 Если (*result.disposition_ != no_error)
989   Объявляет — Disposition d = std::exchange(*result.disposition_, Disposition());
990   Вызывает boost::asio::throw_exception(static_cast<Disposition&&>(d))
992 Возвращает std::move(*result.value_)
```

<a id="sym-1617196"></a>

## boost::asio::detail::awaitable_async_op::awaitable_async_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 1005 · function

```
boost::asio::detail::awaitable_async_op::awaitable_async_op(Op && o,awaitable_frame_base<Executor> * frame,const detail::source_location & location)
```

Границы Ctags · строки 1005–1021

```
1020 Пустое тело функции.
```

<a id="sym-1617197"></a>

## boost::asio::detail::awaitable_async_op::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 1023 · function

```
bool boost::asio::detail::awaitable_async_op::await_ready() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1023–1026

```
1025 Возвращает false
```

<a id="sym-1617198"></a>

## boost::asio::detail::awaitable_async_op::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 1028 · function

```
void boost::asio::detail::awaitable_async_op::await_suspend(coroutine_handle<void>)
```

AST · строки 1028–1043

```
1030 Вызывает frame_->after_suspend( [](void* arg) { awaitable_async_op* self = static_cast<awaitable_async_op*>(arg); #if defined(BOOST_ASIO_ENABLE_HANDLER_TRACKING) # if defined(BOOST_ASIO_HAS_SOURCE_LOCATION) BOOST_ASIO_HANDLER_LOCATION((self->location_.file_name(), self->location_.line(), self->location_.function_name())); # endif // defined(BOOST_ASIO_HAS_SOURCE_LOCATION) #endif // defined(BOOST_ASIO_ENABLE_HANDLER_TRACKING) std::forward<Op&&>(self->op_)( handler_type(self->frame_->detach_thread(), self->result_)); }, this)
```

<a id="sym-1617199"></a>

## boost::asio::detail::awaitable_async_op::await_suspend::__anon6b246c060302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 1032 · function

```
boost::asio::detail::awaitable_async_op::await_suspend::__anon6b246c060302(void* arg)
```

Лямбда AST · строки 1032–1042

```
1031 Захват лямбды — []
1033 Объявляет — awaitable_async_op* self = static_cast<awaitable_async_op*>(arg);
1034 Ветка препроцессора — #if defined(BOOST_ASIO_ENABLE_HANDLER_TRACKING)
1035   Ветка препроцессора — # if defined(BOOST_ASIO_HAS_SOURCE_LOCATION)
1036     Вызывает BOOST_ASIO_HANDLER_LOCATION((self->location_.file_name(), self->location_.line(), self->location_.function_name()))
1040 Вызывает std::forward<Op&&>(self->op_)( handler_type(self->frame_->detach_thread(), self->result_))
```

<a id="sym-1617200"></a>

## boost::asio::detail::awaitable_async_op::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/awaitable.hpp, строка 1045 · function

```
auto boost::asio::detail::awaitable_async_op::await_resume()
```

Возвращает результат handler_type::resume с аргументами result_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1045–1048

```
1047 Возвращает handler_type::resume(result_)
```

<a id="sym-1617201"></a>

## boost::asio::buffered_read_stream::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_read_stream.hpp, строка 30 · function

```
std::size_t boost::asio::buffered_read_stream::fill()
```

AST · строки 30–41

```
32 Объявляет — detail::buffer_resize_guard<detail::buffered_stream_storage> resize_guard(storage_);
34 Объявляет — std::size_t previous_size = storage_.size();
35 Вызывает storage_.resize(storage_.capacity())
36 Вызывает storage_.resize(previous_size + next_layer_.read_some(buffer( storage_.data() + previous_size, storage_.size() - previous_size)))
39 Вызывает resize_guard.commit()
40 Возвращает storage_.size() - previous_size
```

<a id="sym-1617202"></a>

## boost::asio::buffered_read_stream::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_read_stream.hpp, строка 44 · function

```
std::size_t boost::asio::buffered_read_stream::fill(boost::system::error_code & ec)
```

AST · строки 44–56

```
46 Объявляет — detail::buffer_resize_guard<detail::buffered_stream_storage> resize_guard(storage_);
48 Объявляет — std::size_t previous_size = storage_.size();
49 Вызывает storage_.resize(storage_.capacity())
50 Вызывает storage_.resize(previous_size + next_layer_.read_some(buffer( storage_.data() + previous_size, storage_.size() - previous_size), ec))
54 Вызывает resize_guard.commit()
55 Возвращает storage_.size() - previous_size
```

<a id="sym-1617203"></a>

## boost::asio::detail::buffered_fill_handler::buffered_fill_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_read_stream.hpp, строка 64 · function

```
boost::asio::detail::buffered_fill_handler::buffered_fill_handler(detail::buffered_stream_storage & storage,std::size_t previous_size,ReadHandler & handler)
```

AST · строки 64–70

```
66 Инициализирует — : storage_(storage), previous_size_(previous_size), handler_(static_cast<ReadHandler&&>(handler))
69 Пустое тело функции.
```

<a id="sym-1617204"></a>

## boost::asio::detail::buffered_fill_handler::buffered_fill_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_read_stream.hpp, строка 72 · function

```
boost::asio::detail::buffered_fill_handler::buffered_fill_handler(const buffered_fill_handler & other)
```

AST · строки 72–77

```
73 Инициализирует — : storage_(other.storage_), previous_size_(other.previous_size_), handler_(other.handler_)
76 Пустое тело функции.
```

<a id="sym-1617205"></a>

## boost::asio::detail::buffered_fill_handler::buffered_fill_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_read_stream.hpp, строка 79 · function

```
boost::asio::detail::buffered_fill_handler::buffered_fill_handler(buffered_fill_handler && other)
```

AST · строки 79–84

```
80 Инициализирует — : storage_(other.storage_), previous_size_(other.previous_size_), handler_(static_cast<ReadHandler&&>(other.handler_))
83 Пустое тело функции.
```

<a id="sym-1617206"></a>

## boost::asio::detail::buffered_fill_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_read_stream.hpp, строка 86 · function

```
void boost::asio::detail::buffered_fill_handler::operator ()(const boost::system::error_code & ec,const std::size_t bytes_transferred)
```

AST · строки 86–91

```
89 Вызывает storage_.resize(previous_size_ + bytes_transferred)
90 Вызывает static_cast<ReadHandler&&>(handler_)(ec, bytes_transferred)
```

<a id="sym-1617207"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_read_stream.hpp, строка 100 · function

```
bool boost::asio::detail::asio_handler_is_continuation(buffered_fill_handler<ReadHandler> * this_handler)
```

Возвращает результат boost_asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–105

```
103 Возвращает boost_asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-1617208"></a>

## boost::asio::detail::initiate_async_buffered_fill::initiate_async_buffered_fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_read_stream.hpp, строка 114 · function

```
boost::asio::detail::initiate_async_buffered_fill::initiate_async_buffered_fill(remove_reference_t<Stream> & next_layer)
```

AST · строки 114–118

```
116 Инициализирует — : next_layer_(next_layer)
117 Пустое тело функции.
```

<a id="sym-1617209"></a>

## boost::asio::detail::initiate_async_buffered_fill::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_read_stream.hpp, строка 120 · function

```
executor_type boost::asio::detail::initiate_async_buffered_fill::get_executor() const
```

AST · строки 120–123

```
122 Возвращает next_layer_.lowest_layer().get_executor()
```

<a id="sym-1617210"></a>

## boost::asio::detail::initiate_async_buffered_fill::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_read_stream.hpp, строка 126 · function

```
void boost::asio::detail::initiate_async_buffered_fill::operator ()(ReadHandler && handler,buffered_stream_storage * storage) const
```

AST с фрагментами · строки 126–142

```
131 Вызывает BOOST_ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
131 Операция — type_check
133 Объявляет — non_const_lvalue<ReadHandler> handler2(handler);
134 Объявляет — std::size_t previous_size = storage->size();
135 Вызывает storage->resize(storage->capacity())
136 Вызывает next_layer_.async_read_some( buffer( storage->data() + previous_size, storage->size() - previous_size), buffered_fill_handler<decay_t<ReadHandler>>( *storage, previous_size, handler2.value))
```

<a id="sym-1617211"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_read_stream.hpp, строка 158 · function

```
Associator<ReadHandler,DefaultCandidate>::type boost::asio::associator::get(const detail::buffered_fill_handler<ReadHandler> & h)
```

AST · строки 158–162

```
161 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1617212"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_read_stream.hpp, строка 164 · function

```
auto boost::asio::associator::get(const detail::buffered_fill_handler<ReadHandler> & h,const DefaultCandidate & c)
```

AST · строки 164–169

```
168 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1617213"></a>

## boost::asio::buffered_read_stream::async_fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_read_stream.hpp, строка 178 · function

```
decltype(async_initiate<ReadHandler,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_buffered_fill<Stream>> (),handler,declval<detail::buffered_stream_storage * > ())) boost::asio::buffered_read_stream::async_fill(ReadHandler && handler)
```

AST · строки 178–189

```
185 Возвращает async_initiate<ReadHandler, void (boost::system::error_code, std::size_t)>( detail::initiate_async_buffered_fill<Stream>(next_layer_), handler, &storage_)
```

<a id="sym-1617214"></a>

## boost::asio::buffered_read_stream::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_read_stream.hpp, строка 193 · function

```
std::size_t boost::asio::buffered_read_stream::read_some(const MutableBufferSequence & buffers)
```

AST · строки 193–204

```
196 Объявляет — using boost::asio::buffer_size;
197 Если (buffer_size(buffers) == 0)
198   Возвращает 0
200 Если (storage_.empty())
201   Вызывает this->fill()
203 Возвращает this->copy(buffers)
```

<a id="sym-1617215"></a>

## boost::asio::buffered_read_stream::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_read_stream.hpp, строка 208 · function

```
std::size_t boost::asio::buffered_read_stream::read_some(const MutableBufferSequence & buffers,boost::system::error_code & ec)
```

AST · строки 208–221

```
211 Записывает в ec значение boost::system::error_code()
213 Объявляет — using boost::asio::buffer_size;
214 Если (buffer_size(buffers) == 0)
215   Возвращает 0
217 Если (storage_.empty() && !this->fill(ec))
218   Возвращает 0
220 Возвращает this->copy(buffers)
```

<a id="sym-1617216"></a>

## boost::asio::detail::buffered_read_some_handler::buffered_read_some_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_read_stream.hpp, строка 229 · function

```
boost::asio::detail::buffered_read_some_handler::buffered_read_some_handler(detail::buffered_stream_storage & storage,const MutableBufferSequence & buffers,ReadHandler & handler)
```

AST · строки 229–235

```
231 Инициализирует — : storage_(storage), buffers_(buffers), handler_(static_cast<ReadHandler&&>(handler))
234 Пустое тело функции.
```

<a id="sym-1617217"></a>

## boost::asio::detail::buffered_read_some_handler::buffered_read_some_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_read_stream.hpp, строка 237 · function

```
boost::asio::detail::buffered_read_some_handler::buffered_read_some_handler(const buffered_read_some_handler & other)
```

AST · строки 237–242

```
238 Инициализирует — : storage_(other.storage_), buffers_(other.buffers_), handler_(other.handler_)
241 Пустое тело функции.
```

<a id="sym-1617218"></a>

## boost::asio::detail::buffered_read_some_handler::buffered_read_some_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_read_stream.hpp, строка 244 · function

```
boost::asio::detail::buffered_read_some_handler::buffered_read_some_handler(buffered_read_some_handler && other)
```

AST · строки 244–249

```
245 Инициализирует — : storage_(other.storage_), buffers_(other.buffers_), handler_(static_cast<ReadHandler&&>(other.handler_))
248 Пустое тело функции.
```

<a id="sym-1617219"></a>

## boost::asio::detail::buffered_read_some_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_read_stream.hpp, строка 251 · function

```
void boost::asio::detail::buffered_read_some_handler::operator ()(const boost::system::error_code & ec,std::size_t)
```

AST · строки 251–265

```
253 Если (ec || storage_.empty())
255   Объявляет — const std::size_t length = 0;
256   Вызывает static_cast<ReadHandler&&>(handler_)(ec, length)
258 Иначе
260   Объявляет — const std::size_t bytes_copied = boost::asio::buffer_copy( buffers_, storage_.data(), storage_.size());
262   Вызывает storage_.consume(bytes_copied)
263   Вызывает static_cast<ReadHandler&&>(handler_)(ec, bytes_copied)
```

<a id="sym-1617220"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_read_stream.hpp, строка 274 · function

```
bool boost::asio::detail::asio_handler_is_continuation(buffered_read_some_handler<MutableBufferSequence,ReadHandler> * this_handler)
```

Возвращает результат boost_asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–280

```
278 Возвращает boost_asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-1617221"></a>

## boost::asio::detail::initiate_async_buffered_read_some::initiate_async_buffered_read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_read_stream.hpp, строка 289 · function

```
boost::asio::detail::initiate_async_buffered_read_some::initiate_async_buffered_read_some(remove_reference_t<Stream> & next_layer)
```

AST · строки 289–293

```
291 Инициализирует — : next_layer_(next_layer)
292 Пустое тело функции.
```

<a id="sym-1617222"></a>

## boost::asio::detail::initiate_async_buffered_read_some::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_read_stream.hpp, строка 295 · function

```
executor_type boost::asio::detail::initiate_async_buffered_read_some::get_executor() const
```

AST · строки 295–298

```
297 Возвращает next_layer_.lowest_layer().get_executor()
```

<a id="sym-1617223"></a>

## boost::asio::detail::initiate_async_buffered_read_some::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_read_stream.hpp, строка 301 · function

```
void boost::asio::detail::initiate_async_buffered_read_some::operator ()(ReadHandler && handler,buffered_stream_storage * storage,const MutableBufferSequence & buffers) const
```

AST с фрагментами · строки 301–326

```
307 Вызывает BOOST_ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
307 Операция — type_check
309 Объявляет — using boost::asio::buffer_size;
310 Объявляет — non_const_lvalue<ReadHandler> handler2(handler);
311 Если (buffer_size(buffers) == 0 || !storage->empty())
313   Вызывает next_layer_.async_read_some(mutable_buffer(0, 0), buffered_read_some_handler<MutableBufferSequence, decay_t<ReadHandler>>( *storage, buffers, handler2.value))
318 Иначе
320   Вызывает initiate_async_buffered_fill<Stream>(this->next_layer_)( buffered_read_some_handler<MutableBufferSequence, decay_t<ReadHandler>>( *storage, buffers, handler2.value), storage)
```

<a id="sym-1617224"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_read_stream.hpp, строка 343 · function

```
Associator<ReadHandler,DefaultCandidate>::type boost::asio::associator::get(const detail::buffered_read_some_handler<MutableBufferSequence,ReadHandler> & h)
```

AST · строки 343–348

```
347 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1617225"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_read_stream.hpp, строка 350 · function

```
auto boost::asio::associator::get(const detail::buffered_read_some_handler<MutableBufferSequence,ReadHandler> & h,const DefaultCandidate & c)
```

AST · строки 350–357

```
356 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1617226"></a>

## boost::asio::buffered_read_stream::async_read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_read_stream.hpp, строка 366 · function

```
decltype(async_initiate<ReadHandler,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_buffered_read_some<Stream>> (),handler,declval<detail::buffered_stream_storage * > (),buffers)) boost::asio::buffered_read_stream::async_read_some(const MutableBufferSequence & buffers,ReadHandler && handler)
```

AST · строки 366–378

```
374 Возвращает async_initiate<ReadHandler, void (boost::system::error_code, std::size_t)>( detail::initiate_async_buffered_read_some<Stream>(next_layer_), handler, &storage_, buffers)
```

<a id="sym-1617227"></a>

## boost::asio::buffered_read_stream::peek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_read_stream.hpp, строка 382 · function

```
std::size_t boost::asio::buffered_read_stream::peek(const MutableBufferSequence & buffers)
```

AST · строки 382–388

```
385 Если (storage_.empty())
386   Вызывает this->fill()
387 Возвращает this->peek_copy(buffers)
```

<a id="sym-1617228"></a>

## boost::asio::buffered_read_stream::peek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_read_stream.hpp, строка 392 · function

```
std::size_t boost::asio::buffered_read_stream::peek(const MutableBufferSequence & buffers,boost::system::error_code & ec)
```

AST · строки 392–399

```
395 Записывает в ec значение boost::system::error_code()
396 Если (storage_.empty() && !this->fill(ec))
397   Возвращает 0
398 Возвращает this->peek_copy(buffers)
```

<a id="sym-1617229"></a>

## boost::asio::buffered_write_stream::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_write_stream.hpp, строка 29 · function

```
std::size_t boost::asio::buffered_write_stream::flush()
```

AST · строки 29–35

```
31 Объявляет — std::size_t bytes_written = write(next_layer_, buffer(storage_.data(), storage_.size()));
33 Вызывает storage_.consume(bytes_written)
34 Возвращает bytes_written
```

<a id="sym-1617230"></a>

## boost::asio::buffered_write_stream::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_write_stream.hpp, строка 38 · function

```
std::size_t boost::asio::buffered_write_stream::flush(boost::system::error_code & ec)
```

AST · строки 38–45

```
40 Объявляет — std::size_t bytes_written = write(next_layer_, buffer(storage_.data(), storage_.size()), transfer_all(), ec);
43 Вызывает storage_.consume(bytes_written)
44 Возвращает bytes_written
```

<a id="sym-1617231"></a>

## boost::asio::detail::buffered_flush_handler::buffered_flush_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_write_stream.hpp, строка 53 · function

```
boost::asio::detail::buffered_flush_handler::buffered_flush_handler(detail::buffered_stream_storage & storage,WriteHandler & handler)
```

AST · строки 53–58

```
55 Инициализирует — : storage_(storage), handler_(static_cast<WriteHandler&&>(handler))
57 Пустое тело функции.
```

<a id="sym-1617232"></a>

## boost::asio::detail::buffered_flush_handler::buffered_flush_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_write_stream.hpp, строка 60 · function

```
boost::asio::detail::buffered_flush_handler::buffered_flush_handler(const buffered_flush_handler & other)
```

AST · строки 60–64

```
61 Инициализирует — : storage_(other.storage_), handler_(other.handler_)
63 Пустое тело функции.
```

<a id="sym-1617233"></a>

## boost::asio::detail::buffered_flush_handler::buffered_flush_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_write_stream.hpp, строка 66 · function

```
boost::asio::detail::buffered_flush_handler::buffered_flush_handler(buffered_flush_handler && other)
```

AST · строки 66–70

```
67 Инициализирует — : storage_(other.storage_), handler_(static_cast<WriteHandler&&>(other.handler_))
69 Пустое тело функции.
```

<a id="sym-1617234"></a>

## boost::asio::detail::buffered_flush_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_write_stream.hpp, строка 72 · function

```
void boost::asio::detail::buffered_flush_handler::operator ()(const boost::system::error_code & ec,const std::size_t bytes_written)
```

AST · строки 72–77

```
75 Вызывает storage_.consume(bytes_written)
76 Вызывает static_cast<WriteHandler&&>(handler_)(ec, bytes_written)
```

<a id="sym-1617235"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_write_stream.hpp, строка 85 · function

```
bool boost::asio::detail::asio_handler_is_continuation(buffered_flush_handler<WriteHandler> * this_handler)
```

Возвращает результат boost_asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–90

```
88 Возвращает boost_asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-1617236"></a>

## boost::asio::detail::initiate_async_buffered_flush::initiate_async_buffered_flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_write_stream.hpp, строка 99 · function

```
boost::asio::detail::initiate_async_buffered_flush::initiate_async_buffered_flush(remove_reference_t<Stream> & next_layer)
```

AST · строки 99–103

```
101 Инициализирует — : next_layer_(next_layer)
102 Пустое тело функции.
```

<a id="sym-1617237"></a>

## boost::asio::detail::initiate_async_buffered_flush::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_write_stream.hpp, строка 105 · function

```
executor_type boost::asio::detail::initiate_async_buffered_flush::get_executor() const
```

AST · строки 105–108

```
107 Возвращает next_layer_.lowest_layer().get_executor()
```

<a id="sym-1617238"></a>

## boost::asio::detail::initiate_async_buffered_flush::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_write_stream.hpp, строка 111 · function

```
void boost::asio::detail::initiate_async_buffered_flush::operator ()(WriteHandler && handler,buffered_stream_storage * storage) const
```

AST с фрагментами · строки 111–122

```
116 Вызывает BOOST_ASIO_WRITE_HANDLER_CHECK(WriteHandler, handler)
116 Операция — type_check
118 Объявляет — non_const_lvalue<WriteHandler> handler2(handler);
119 Вызывает async_write(next_layer_, buffer(storage->data(), storage->size()), buffered_flush_handler<decay_t<WriteHandler>>( *storage, handler2.value))
```

<a id="sym-1617239"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_write_stream.hpp, строка 138 · function

```
Associator<WriteHandler,DefaultCandidate>::type boost::asio::associator::get(const detail::buffered_flush_handler<WriteHandler> & h)
```

AST · строки 138–142

```
141 Возвращает Associator<WriteHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1617240"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_write_stream.hpp, строка 144 · function

```
auto boost::asio::associator::get(const detail::buffered_flush_handler<WriteHandler> & h,const DefaultCandidate & c)
```

AST · строки 144–149

```
148 Возвращает Associator<WriteHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1617241"></a>

## boost::asio::buffered_write_stream::async_flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_write_stream.hpp, строка 158 · function

```
decltype(async_initiate<WriteHandler,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_buffered_flush<Stream>> (),handler,declval<detail::buffered_stream_storage * > ())) boost::asio::buffered_write_stream::async_flush(WriteHandler && handler)
```

AST · строки 158–169

```
165 Возвращает async_initiate<WriteHandler, void (boost::system::error_code, std::size_t)>( detail::initiate_async_buffered_flush<Stream>(next_layer_), handler, &storage_)
```

<a id="sym-1617242"></a>

## boost::asio::buffered_write_stream::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_write_stream.hpp, строка 173 · function

```
std::size_t boost::asio::buffered_write_stream::write_some(const ConstBufferSequence & buffers)
```

AST · строки 173–184

```
176 Объявляет — using boost::asio::buffer_size;
177 Если (buffer_size(buffers) == 0)
178   Возвращает 0
180 Если (storage_.size() == storage_.capacity())
181   Вызывает this->flush()
183 Возвращает this->copy(buffers)
```

<a id="sym-1617243"></a>

## boost::asio::buffered_write_stream::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_write_stream.hpp, строка 188 · function

```
std::size_t boost::asio::buffered_write_stream::write_some(const ConstBufferSequence & buffers,boost::system::error_code & ec)
```

AST · строки 188–201

```
191 Записывает в ec значение boost::system::error_code()
193 Объявляет — using boost::asio::buffer_size;
194 Если (buffer_size(buffers) == 0)
195   Возвращает 0
197 Если (storage_.size() == storage_.capacity() && !flush(ec))
198   Возвращает 0
200 Возвращает this->copy(buffers)
```

<a id="sym-1617244"></a>

## boost::asio::detail::buffered_write_some_handler::buffered_write_some_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_write_stream.hpp, строка 209 · function

```
boost::asio::detail::buffered_write_some_handler::buffered_write_some_handler(detail::buffered_stream_storage & storage,const ConstBufferSequence & buffers,WriteHandler & handler)
```

AST · строки 209–215

```
211 Инициализирует — : storage_(storage), buffers_(buffers), handler_(static_cast<WriteHandler&&>(handler))
214 Пустое тело функции.
```

<a id="sym-1617245"></a>

## boost::asio::detail::buffered_write_some_handler::buffered_write_some_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_write_stream.hpp, строка 217 · function

```
boost::asio::detail::buffered_write_some_handler::buffered_write_some_handler(const buffered_write_some_handler & other)
```

AST · строки 217–222

```
218 Инициализирует — : storage_(other.storage_), buffers_(other.buffers_), handler_(other.handler_)
221 Пустое тело функции.
```

<a id="sym-1617246"></a>

## boost::asio::detail::buffered_write_some_handler::buffered_write_some_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_write_stream.hpp, строка 224 · function

```
boost::asio::detail::buffered_write_some_handler::buffered_write_some_handler(buffered_write_some_handler && other)
```

AST · строки 224–229

```
225 Инициализирует — : storage_(other.storage_), buffers_(other.buffers_), handler_(static_cast<WriteHandler&&>(other.handler_))
228 Пустое тело функции.
```

<a id="sym-1617247"></a>

## boost::asio::detail::buffered_write_some_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_write_stream.hpp, строка 231 · function

```
void boost::asio::detail::buffered_write_some_handler::operator ()(const boost::system::error_code & ec,std::size_t)
```

AST · строки 231–251

```
233 Если (ec)
235   Объявляет — const std::size_t length = 0;
236   Вызывает static_cast<WriteHandler&&>(handler_)(ec, length)
238 Иначе
240   Объявляет — using boost::asio::buffer_size;
241   Объявляет — std::size_t orig_size = storage_.size();
242   Объявляет — std::size_t space_avail = storage_.capacity() - orig_size;
243   Объявляет — std::size_t bytes_avail = buffer_size(buffers_);
244   Объявляет — std::size_t length = bytes_avail < space_avail ? bytes_avail : space_avail;
246   Вызывает storage_.resize(orig_size + length)
247   Объявляет — const std::size_t bytes_copied = boost::asio::buffer_copy( storage_.data() + orig_size, buffers_, length);
249   Вызывает static_cast<WriteHandler&&>(handler_)(ec, bytes_copied)
```

<a id="sym-1617248"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_write_stream.hpp, строка 260 · function

```
bool boost::asio::detail::asio_handler_is_continuation(buffered_write_some_handler<ConstBufferSequence,WriteHandler> * this_handler)
```

Возвращает результат boost_asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–266

```
264 Возвращает boost_asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-1617249"></a>

## boost::asio::detail::initiate_async_buffered_write_some::initiate_async_buffered_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_write_stream.hpp, строка 275 · function

```
boost::asio::detail::initiate_async_buffered_write_some::initiate_async_buffered_write_some(remove_reference_t<Stream> & next_layer)
```

AST · строки 275–279

```
277 Инициализирует — : next_layer_(next_layer)
278 Пустое тело функции.
```

<a id="sym-1617250"></a>

## boost::asio::detail::initiate_async_buffered_write_some::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_write_stream.hpp, строка 281 · function

```
executor_type boost::asio::detail::initiate_async_buffered_write_some::get_executor() const
```

AST · строки 281–284

```
283 Возвращает next_layer_.lowest_layer().get_executor()
```

<a id="sym-1617251"></a>

## boost::asio::detail::initiate_async_buffered_write_some::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_write_stream.hpp, строка 287 · function

```
void boost::asio::detail::initiate_async_buffered_write_some::operator ()(WriteHandler && handler,buffered_stream_storage * storage,const ConstBufferSequence & buffers) const
```

AST с фрагментами · строки 287–312

```
293 Вызывает BOOST_ASIO_WRITE_HANDLER_CHECK(WriteHandler, handler)
293 Операция — type_check
295 Объявляет — using boost::asio::buffer_size;
296 Объявляет — non_const_lvalue<WriteHandler> handler2(handler);
297 Если (buffer_size(buffers) == 0 || storage->size() < storage->capacity())
299   Вызывает next_layer_.async_write_some(const_buffer(0, 0), buffered_write_some_handler<ConstBufferSequence, decay_t<WriteHandler>>( *storage, buffers, handler2.value))
304 Иначе
306   Вызывает initiate_async_buffered_flush<Stream>(this->next_layer_)( buffered_write_some_handler<ConstBufferSequence, decay_t<WriteHandler>>( *storage, buffers, handler2.value), storage)
```

<a id="sym-1617252"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_write_stream.hpp, строка 329 · function

```
Associator<WriteHandler,DefaultCandidate>::type boost::asio::associator::get(const detail::buffered_write_some_handler<ConstBufferSequence,WriteHandler> & h)
```

AST · строки 329–334

```
333 Возвращает Associator<WriteHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1617253"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_write_stream.hpp, строка 336 · function

```
auto boost::asio::associator::get(const detail::buffered_write_some_handler<ConstBufferSequence,WriteHandler> & h,const DefaultCandidate & c)
```

AST · строки 336–343

```
342 Возвращает Associator<WriteHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1617254"></a>

## boost::asio::buffered_write_stream::async_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_write_stream.hpp, строка 352 · function

```
decltype(async_initiate<WriteHandler,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_buffered_write_some<Stream>> (),handler,declval<detail::buffered_stream_storage * > (),buffers)) boost::asio::buffered_write_stream::async_write_some(const ConstBufferSequence & buffers,WriteHandler && handler)
```

AST · строки 352–364

```
360 Возвращает async_initiate<WriteHandler, void (boost::system::error_code, std::size_t)>( detail::initiate_async_buffered_write_some<Stream>(next_layer_), handler, &storage_, buffers)
```

<a id="sym-1617255"></a>

## boost::asio::buffered_write_stream::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/buffered_write_stream.hpp, строка 368 · function

```
std::size_t boost::asio::buffered_write_stream::copy(const ConstBufferSequence & buffers)
```

AST · строки 368–379

```
371 Объявляет — using boost::asio::buffer_size;
372 Объявляет — std::size_t orig_size = storage_.size();
373 Объявляет — std::size_t space_avail = storage_.capacity() - orig_size;
374 Объявляет — std::size_t bytes_avail = buffer_size(buffers);
375 Объявляет — std::size_t length = bytes_avail < space_avail ? bytes_avail : space_avail;
376 Вызывает storage_.resize(orig_size + length)
377 Возвращает boost::asio::buffer_copy( storage_.data() + orig_size, buffers, length)
```

<a id="sym-1617256"></a>

## boost::asio::detail::initiate_cancel_after::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/cancel_after.hpp, строка 37 · function

```
void boost::asio::detail::initiate_cancel_after::operator ()(Handler && handler,const chrono::duration<Rep,Period> & timeout,cancellation_type_t cancel_type,Args &&...args)
```

AST · строки 37–55

```
41 Операция — using op = detail::timed_cancel_op<decay_t<Handler>, basic_waitable_timer<Clock, WaitTraits>, Signatures...>;
44 Объявляет — non_const_lvalue<Handler> handler2(handler);
45 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler2.value), op::ptr::allocate(handler2.value), 0 };
47 Записывает в p.p значение new (p.v) op(handler2.value, basic_waitable_timer<Clock, WaitTraits, typename Initiation::executor_type>(this->get_executor(), timeout), cancel_type)
52 Объявляет — op* o = p.p;
53 Записывает в p.v значение p.p = 0
54 Вызывает o->start(static_cast<Initiation&&>(*this), static_cast<Args&&>(args)...)
```

<a id="sym-1617257"></a>

## boost::asio::detail::initiate_cancel_after::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/cancel_after.hpp, строка 58 · function

```
void boost::asio::detail::initiate_cancel_after::operator ()(Handler && handler,const chrono::duration<Rep,Period> & timeout,cancellation_type_t cancel_type,Args &&...args) const
```

AST · строки 58–77

```
62 Операция — using op = detail::timed_cancel_op<decay_t<Handler>, basic_waitable_timer<Clock, WaitTraits>, Signatures...>;
65 Объявляет — non_const_lvalue<Handler> handler2(handler);
66 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler2.value), op::ptr::allocate(handler2.value), 0 };
68 Записывает в p.p значение new (p.v) op(handler2.value, basic_waitable_timer<Clock, WaitTraits, typename Initiation::executor_type>(this->get_executor(), timeout), cancel_type)
73 Объявляет — op* o = p.p;
74 Записывает в p.v значение p.p = 0
75 Вызывает o->start(static_cast<const Initiation&>(*this), static_cast<Args&&>(args)...)
```

<a id="sym-1617258"></a>

## boost::asio::detail::initiate_cancel_after_timer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/cancel_after.hpp, строка 87 · function

```
void boost::asio::detail::initiate_cancel_after_timer::operator ()(Handler && handler,basic_waitable_timer<Clock,WaitTraits,Executor> * timer,const chrono::duration<Rep,Period> & timeout,cancellation_type_t cancel_type,Args &&...args)
```

AST · строки 87–104

```
92 Операция — using op = detail::timed_cancel_op<decay_t<Handler>, basic_waitable_timer<Clock, WaitTraits, Executor>&, Signatures...>;
95 Объявляет — non_const_lvalue<Handler> handler2(handler);
96 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler2.value), op::ptr::allocate(handler2.value), 0 };
98 Вызывает timer->expires_after(timeout)
99 Записывает в p.p значение new (p.v) op(handler2.value, *timer, cancel_type)
101 Объявляет — op* o = p.p;
102 Записывает в p.v значение p.p = 0
103 Вызывает o->start(static_cast<Initiation&&>(*this), static_cast<Args&&>(args)...)
```

<a id="sym-1617259"></a>

## boost::asio::detail::initiate_cancel_after_timer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/cancel_after.hpp, строка 107 · function

```
void boost::asio::detail::initiate_cancel_after_timer::operator ()(Handler && handler,basic_waitable_timer<Clock,WaitTraits,Executor> * timer,const chrono::duration<Rep,Period> & timeout,cancellation_type_t cancel_type,Args &&...args) const
```

AST · строки 107–125

```
112 Операция — using op = detail::timed_cancel_op<decay_t<Handler>, basic_waitable_timer<Clock, WaitTraits, Executor>&, Signatures...>;
115 Объявляет — non_const_lvalue<Handler> handler2(handler);
116 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler2.value), op::ptr::allocate(handler2.value), 0 };
118 Вызывает timer->expires_after(timeout)
119 Записывает в p.p значение new (p.v) op(handler2.value, *timer, cancel_type)
121 Объявляет — op* o = p.p;
122 Записывает в p.v значение p.p = 0
123 Вызывает o->start(static_cast<const Initiation&>(*this), static_cast<Args&&>(args)...)
```

<a id="sym-1617260"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/cancel_after.hpp, строка 139 · function

```
decltype(async_initiate<conditional_t<is_const<remove_reference_t<RawCompletionToken>>::value,const CompletionToken,CompletionToken>,Signatures...> (declval<detail::initiate_cancel_after<decay_t<Initiation>,Clock,WaitTraits,Signatures...>> (),token.token_,token.timeout_,token.cancel_type_,static_cast<Args &&> (args)...)) boost::asio::async_result::initiate(Initiation && initiation,RawCompletionToken && token,Args &&...args)
```

AST · строки 139–162

```
152 Возвращает async_initiate< conditional_t< is_const<remove_reference_t<RawCompletionToken>>::value, const CompletionToken, CompletionToken>, Signatures...>( detail::initiate_cancel_after< decay_t<Initiation>, Clock, WaitTraits, Signatures...>( static_cast<Initiation&&>(initiation)), token.token_, token.timeout_, token.cancel_type_, static_cast<Args&&>(args)...)
```

<a id="sym-1617261"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/cancel_after.hpp, строка 173 · function

```
decltype(async_initiate<conditional_t<is_const<remove_reference_t<RawCompletionToken>>::value,const CompletionToken,CompletionToken>,Signatures...> (declval<detail::initiate_cancel_after_timer<decay_t<Initiation>,Clock,WaitTraits,Executor,Signatures...>> (),token.token_,& token.timer_,token.timeout_,token.cancel_type_,static_cast<Args &&> (args)...)) boost::asio::async_result::initiate(Initiation && initiation,RawCompletionToken && token,Args &&...args)
```

AST · строки 173–196

```
186 Возвращает async_initiate< conditional_t< is_const<remove_reference_t<RawCompletionToken>>::value, const CompletionToken, CompletionToken>, Signatures...>( detail::initiate_cancel_after_timer< decay_t<Initiation>, Clock, WaitTraits, Executor, Signatures...>( static_cast<Initiation&&>(initiation)), token.token_, &token.timer_, token.timeout_, token.cancel_type_, static_cast<Args&&>(args)...)
```

<a id="sym-1617262"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/cancel_after.hpp, строка 203 · function

```
decltype(async_initiate<const cancel_after_t<default_completion_token_t<associated_executor_t<Initiation>>,Clock,WaitTraits> &,Signatures...> (static_cast<Initiation &&> (initiation),cancel_after_t<default_completion_token_t<associated_executor_t<Initiation>>,Clock,WaitTraits> (default_completion_token_t<associated_executor_t<Initiation>>{},token.timeout_,token.cancel_type_),static_cast<Args &&> (args)...)) boost::asio::async_result::initiate(Initiation && initiation,RawCompletionToken && token,Args &&...args)
```

AST · строки 203–231

```
219 Возвращает async_initiate< const cancel_after_t< default_completion_token_t<associated_executor_t<Initiation>>, Clock, WaitTraits>&, Signatures...>( static_cast<Initiation&&>(initiation), cancel_after_t< default_completion_token_t<associated_executor_t<Initiation>>, Clock, WaitTraits>( default_completion_token_t<associated_executor_t<Initiation>>{}, token.timeout_, token.cancel_type_), static_cast<Args&&>(args)...)
```

<a id="sym-1617263"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/cancel_after.hpp, строка 240 · function

```
decltype(async_initiate<Signatures...> (static_cast<Initiation &&> (initiation),cancel_after_timer<default_completion_token_t<associated_executor_t<Initiation>>,Clock,WaitTraits,Executor> (default_completion_token_t<associated_executor_t<Initiation>>{},token.timer_,token.timeout_,token.cancel_type_),static_cast<Args &&> (args)...)) boost::asio::async_result::initiate(Initiation && initiation,RawCompletionToken && token,Args &&...args)
```

AST · строки 240–260

```
252 Возвращает async_initiate<Signatures...>( static_cast<Initiation&&>(initiation), cancel_after_timer< default_completion_token_t<associated_executor_t<Initiation>>, Clock, WaitTraits, Executor>( default_completion_token_t<associated_executor_t<Initiation>>{}, token.timer_, token.timeout_, token.cancel_type_), static_cast<Args&&>(args)...)
```

<a id="sym-1617264"></a>

## boost::asio::detail::initiate_cancel_at::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/cancel_at.hpp, строка 37 · function

```
void boost::asio::detail::initiate_cancel_at::operator ()(Handler && handler,const chrono::time_point<Clock,Duration> & expiry,cancellation_type_t cancel_type,Args &&...args)
```

AST · строки 37–55

```
41 Операция — using op = detail::timed_cancel_op<decay_t<Handler>, basic_waitable_timer<Clock, WaitTraits>, Signatures...>;
44 Объявляет — non_const_lvalue<Handler> handler2(handler);
45 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler2.value), op::ptr::allocate(handler2.value), 0 };
47 Записывает в p.p значение new (p.v) op(handler2.value, basic_waitable_timer<Clock, WaitTraits, typename Initiation::executor_type>(this->get_executor(), expiry), cancel_type)
52 Объявляет — op* o = p.p;
53 Записывает в p.v значение p.p = 0
54 Вызывает o->start(static_cast<Initiation&&>(*this), static_cast<Args&&>(args)...)
```

<a id="sym-1617265"></a>

## boost::asio::detail::initiate_cancel_at::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/cancel_at.hpp, строка 58 · function

```
void boost::asio::detail::initiate_cancel_at::operator ()(Handler && handler,const chrono::time_point<Clock,Duration> & expiry,cancellation_type_t cancel_type,Args &&...args) const
```

AST · строки 58–77

```
62 Операция — using op = detail::timed_cancel_op<decay_t<Handler>, basic_waitable_timer<Clock, WaitTraits>, Signatures...>;
65 Объявляет — non_const_lvalue<Handler> handler2(handler);
66 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler2.value), op::ptr::allocate(handler2.value), 0 };
68 Записывает в p.p значение new (p.v) op(handler2.value, basic_waitable_timer<Clock, WaitTraits, typename Initiation::executor_type>(this->get_executor(), expiry), cancel_type)
73 Объявляет — op* o = p.p;
74 Записывает в p.v значение p.p = 0
75 Вызывает o->start(static_cast<const Initiation&>(*this), static_cast<Args&&>(args)...)
```

<a id="sym-1617266"></a>

## boost::asio::detail::initiate_cancel_at_timer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/cancel_at.hpp, строка 87 · function

```
void boost::asio::detail::initiate_cancel_at_timer::operator ()(Handler && handler,basic_waitable_timer<Clock,WaitTraits,Executor> * timer,const chrono::time_point<Clock,Duration> & expiry,cancellation_type_t cancel_type,Args &&...args)
```

AST · строки 87–104

```
92 Операция — using op = detail::timed_cancel_op<decay_t<Handler>, basic_waitable_timer<Clock, WaitTraits, Executor>&, Signatures...>;
95 Объявляет — non_const_lvalue<Handler> handler2(handler);
96 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler2.value), op::ptr::allocate(handler2.value), 0 };
98 Вызывает timer->expires_at(expiry)
99 Записывает в p.p значение new (p.v) op(handler2.value, *timer, cancel_type)
101 Объявляет — op* o = p.p;
102 Записывает в p.v значение p.p = 0
103 Вызывает o->start(static_cast<Initiation&&>(*this), static_cast<Args&&>(args)...)
```

<a id="sym-1617267"></a>

## boost::asio::detail::initiate_cancel_at_timer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/cancel_at.hpp, строка 107 · function

```
void boost::asio::detail::initiate_cancel_at_timer::operator ()(Handler && handler,basic_waitable_timer<Clock,WaitTraits,Executor> * timer,const chrono::time_point<Clock,Duration> & expiry,cancellation_type_t cancel_type,Args &&...args) const
```

AST · строки 107–125

```
112 Операция — using op = detail::timed_cancel_op<decay_t<Handler>, basic_waitable_timer<Clock, WaitTraits, Executor>&, Signatures...>;
115 Объявляет — non_const_lvalue<Handler> handler2(handler);
116 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler2.value), op::ptr::allocate(handler2.value), 0 };
118 Вызывает timer->expires_at(expiry)
119 Записывает в p.p значение new (p.v) op(handler2.value, *timer, cancel_type)
121 Объявляет — op* o = p.p;
122 Записывает в p.v значение p.p = 0
123 Вызывает o->start(static_cast<const Initiation&>(*this), static_cast<Args&&>(args)...)
```

<a id="sym-1617268"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/cancel_at.hpp, строка 139 · function

```
decltype(async_initiate<conditional_t<is_const<remove_reference_t<RawCompletionToken>>::value,const CompletionToken,CompletionToken>,Signatures...> (declval<detail::initiate_cancel_at<decay_t<Initiation>,Clock,WaitTraits,Signatures...>> (),token.token_,token.expiry_,token.cancel_type_,static_cast<Args &&> (args)...)) boost::asio::async_result::initiate(Initiation && initiation,RawCompletionToken && token,Args &&...args)
```

AST · строки 139–162

```
152 Возвращает async_initiate< conditional_t< is_const<remove_reference_t<RawCompletionToken>>::value, const CompletionToken, CompletionToken>, Signatures...>( detail::initiate_cancel_at< decay_t<Initiation>, Clock, WaitTraits, Signatures...>( static_cast<Initiation&&>(initiation)), token.token_, token.expiry_, token.cancel_type_, static_cast<Args&&>(args)...)
```

<a id="sym-1617269"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/cancel_at.hpp, строка 173 · function

```
decltype(async_initiate<conditional_t<is_const<remove_reference_t<RawCompletionToken>>::value,const CompletionToken,CompletionToken>,Signatures...> (declval<detail::initiate_cancel_at_timer<decay_t<Initiation>,Clock,WaitTraits,Executor,Signatures...>> (),token.token_,& token.timer_,token.expiry_,token.cancel_type_,static_cast<Args &&> (args)...)) boost::asio::async_result::initiate(Initiation && initiation,RawCompletionToken && token,Args &&...args)
```

AST · строки 173–196

```
186 Возвращает async_initiate< conditional_t< is_const<remove_reference_t<RawCompletionToken>>::value, const CompletionToken, CompletionToken>, Signatures...>( detail::initiate_cancel_at_timer< decay_t<Initiation>, Clock, WaitTraits, Executor, Signatures...>( static_cast<Initiation&&>(initiation)), token.token_, &token.timer_, token.expiry_, token.cancel_type_, static_cast<Args&&>(args)...)
```

<a id="sym-1617270"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/cancel_at.hpp, строка 203 · function

```
decltype(async_initiate<const cancel_at_t<default_completion_token_t<associated_executor_t<Initiation>>,Clock,WaitTraits> &,Signatures...> (static_cast<Initiation &&> (initiation),cancel_at_t<default_completion_token_t<associated_executor_t<Initiation>>,Clock,WaitTraits> (default_completion_token_t<associated_executor_t<Initiation>>{},token.expiry_,token.cancel_type_),static_cast<Args &&> (args)...)) boost::asio::async_result::initiate(Initiation && initiation,RawCompletionToken && token,Args &&...args)
```

AST · строки 203–231

```
219 Возвращает async_initiate< const cancel_at_t< default_completion_token_t<associated_executor_t<Initiation>>, Clock, WaitTraits>&, Signatures...>( static_cast<Initiation&&>(initiation), cancel_at_t< default_completion_token_t<associated_executor_t<Initiation>>, Clock, WaitTraits>( default_completion_token_t<associated_executor_t<Initiation>>{}, token.expiry_, token.cancel_type_), static_cast<Args&&>(args)...)
```

<a id="sym-1617271"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/cancel_at.hpp, строка 240 · function

```
decltype(async_initiate<Signatures...> (static_cast<Initiation &&> (initiation),cancel_at_timer<default_completion_token_t<associated_executor_t<Initiation>>,Clock,WaitTraits,Executor> (default_completion_token_t<associated_executor_t<Initiation>>{},token.timer_,token.expiry_,token.cancel_type_),static_cast<Args &&> (args)...)) boost::asio::async_result::initiate(Initiation && initiation,RawCompletionToken && token,Args &&...args)
```

AST · строки 240–260

```
252 Возвращает async_initiate<Signatures...>( static_cast<Initiation&&>(initiation), cancel_at_timer< default_completion_token_t<associated_executor_t<Initiation>>, Clock, WaitTraits, Executor>( default_completion_token_t<associated_executor_t<Initiation>>{}, token.timer_, token.expiry_, token.cancel_type_), static_cast<Args&&>(args)...)
```

<a id="sym-1617272"></a>

## boost::asio::cancellation_signal::~cancellation_signal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/cancellation_signal.ipp, строка 28 · function

```
boost::asio::cancellation_signal::~cancellation_signal()
```

AST · строки 28–38

```
30 Если (handler_)
32   Объявляет — std::pair<void*, std::size_t> mem = handler_->destroy();
33   Вызывает detail::thread_info_base::deallocate( detail::thread_info_base::cancellation_signal_tag(), detail::thread_context::top_of_thread_call_stack(), mem.first, mem.second)
```

<a id="sym-1617273"></a>

## boost::asio::cancellation_slot::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/cancellation_signal.ipp, строка 40 · function

```
void boost::asio::cancellation_slot::clear()
```

AST · строки 40–51

```
42 Если (handler_ != 0 && *handler_ != 0)
44   Объявляет — std::pair<void*, std::size_t> mem = (*handler_)->destroy();
45   Вызывает detail::thread_info_base::deallocate( detail::thread_info_base::cancellation_signal_tag(), detail::thread_context::top_of_thread_call_stack(), mem.first, mem.second)
49   Записывает в *handler_ значение 0
```

<a id="sym-1617274"></a>

## boost::asio::cancellation_slot::prepare_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/cancellation_signal.ipp, строка 53 · function

```
std::pair<void *,std::size_t> boost::asio::cancellation_slot::prepare_memory(std::size_t size,std::size_t align)
```

AST · строки 53–80

```
56 Вызывает assert(handler_)
57 Объявляет — std::pair<void*, std::size_t> mem;
58 Если (*handler_)
60   Записывает в mem значение (*handler_)->destroy()
61   Записывает в *handler_ значение 0
63 Если (size > mem.second || reinterpret_cast<std::size_t>(mem.first) % align != 0)
66   Если (mem.first)
68     Вызывает detail::thread_info_base::deallocate( detail::thread_info_base::cancellation_signal_tag(), detail::thread_context::top_of_thread_call_stack(), mem.first, mem.second)
73   Записывает в mem.first значение detail::thread_info_base::allocate( detail::thread_info_base::cancellation_signal_tag(), detail::thread_context::top_of_thread_call_stack(), size, align)
77   Записывает в mem.second значение size
79 Возвращает mem
```

<a id="sym-1617275"></a>

## boost::asio::cancellation_slot::auto_delete_helper::~auto_delete_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/cancellation_signal.ipp, строка 82 · function

```
boost::asio::cancellation_slot::auto_delete_helper::~auto_delete_helper()
```

Границы Ctags · строки 82–91

```
84 Если (mem.first)
86   Вызывает detail::thread_info_base::deallocate( detail::thread_info_base::cancellation_signal_tag(), detail::thread_context::top_of_thread_call_stack(), mem.first, mem.second)
```

<a id="sym-1617276"></a>

## boost::asio::detail::co_spawn_work_guard::co_spawn_work_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/co_spawn.hpp, строка 45 · function

```
boost::asio::detail::co_spawn_work_guard::co_spawn_work_guard(const Executor & ex)
```

AST · строки 45–48

```
46 Инициализирует — : executor_(boost::asio::prefer(ex, execution::outstanding_work.tracked))
47 Пустое тело функции.
```

<a id="sym-1617277"></a>

## boost::asio::detail::co_spawn_work_guard::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/co_spawn.hpp, строка 50 · function

```
executor_type boost::asio::detail::co_spawn_work_guard::get_executor() const
```

AST · строки 50–53

```
52 Возвращает executor_
```

<a id="sym-1617278"></a>

## boost::asio::detail::co_spawn_work_guard::co_spawn_work_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/co_spawn.hpp, строка 67 · function

```
boost::asio::detail::co_spawn_work_guard::co_spawn_work_guard(const Executor & ex)
```

AST · строки 67–70

```
68 Инициализирует — : executor_work_guard<Executor>(ex)
69 Пустое тело функции.
```

<a id="sym-1617279"></a>

## boost::asio::detail::co_spawn_state::co_spawn_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/co_spawn.hpp, строка 80 · function

```
boost::asio::detail::co_spawn_state::co_spawn_state(H && h,const Executor & ex,F && f)
```

AST · строки 80–86

```
81 Инициализирует — : handler(std::forward<H>(h)), spawn_work(ex), handler_work(boost::asio::get_associated_executor(handler, ex)), function(std::forward<F>(f))
85 Пустое тело функции.
```

<a id="sym-1617280"></a>

## boost::asio::detail::co_spawn_state::co_spawn_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/co_spawn.hpp, строка 105 · function

```
boost::asio::detail::co_spawn_state::co_spawn_state(H && h,const Executor & ex,F && f)
```

AST · строки 105–110

```
106 Инициализирует — : handler(std::forward<H>(h)), handler_work(ex), function(std::forward<F>(f))
109 Пустое тело функции.
```

<a id="sym-1617281"></a>

## boost::asio::detail::co_spawn_dispatch::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/co_spawn.hpp, строка 120 · function

```
decltype(boost::asio::dispatch (std::forward<CompletionToken> (token))) boost::asio::detail::co_spawn_dispatch::operator ()(CompletionToken && token) const
```

AST · строки 120–124

```
123 Возвращает boost::asio::dispatch(std::forward<CompletionToken>(token))
```

<a id="sym-1617282"></a>

## boost::asio::detail::co_spawn_post::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/co_spawn.hpp, строка 130 · function

```
decltype(boost::asio::post (std::forward<CompletionToken> (token))) boost::asio::detail::co_spawn_post::operator ()(CompletionToken && token) const
```

AST · строки 130–134

```
133 Возвращает boost::asio::post(std::forward<CompletionToken>(token))
```

<a id="sym-1617283"></a>

## boost::asio::detail::co_spawn_entry_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/co_spawn.hpp, строка 138 · function

```
awaitable<awaitable_thread_entry_point,Executor> boost::asio::detail::co_spawn_entry_point(awaitable<T,Executor> *,co_spawn_state<Handler,Executor,Function> s)
```

AST с фрагментами · строки 138–191

```
141 Операция — (void) co_await co_spawn_dispatch{}
143 Записывает в (co_await awaitable_thread_has_context_switched{}) значение false
144 Объявляет — std::exception_ptr e = nullptr;
145 Объявляет — bool done = false;
146 Ветка препроцессора — #if !defined(BOOST_ASIO_NO_EXCEPTIONS)
147   Фрагмент с неоднозначным синтаксисом — try
150 Объявляет — T t = co_await s.function();
152 Записывает в done значение true
154 Объявляет — bool switched = (co_await awaitable_thread_has_context_switched{});
155 Если (!switched)
157   Операция — co_await this_coro::throw_if_cancelled(false)
158   Операция — (void) co_await co_spawn_post()
161 Вызывает (dispatch)(s.handler_work.get_executor(), [handler = std::move(s.handler), t = std::move(t)]() mutable { std::move(handler)(std::exception_ptr(), std::move(t)); })
167 Завершает корутину — co_return;
169 Ветка препроцессора — #if !defined(BOOST_ASIO_NO_EXCEPTIONS)
170   Вложенное определение — catch (...)
179 Объявляет — bool switched = (co_await awaitable_thread_has_context_switched{});
180 Если (!switched)
182   Операция — co_await this_coro::throw_if_cancelled(false)
183   Операция — (void) co_await co_spawn_post()
186 Вызывает (dispatch)(s.handler_work.get_executor(), [handler = std::move(s.handler), e]() mutable { std::move(handler)(e, T()); })
```

<a id="sym-1617284"></a>

## boost::asio::detail::co_spawn_entry_point::__anonab9eaaf60102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/co_spawn.hpp, строка 163 · function

```
boost::asio::detail::co_spawn_entry_point::__anonab9eaaf60102()
```

Лямбда AST · строки 163–165

```
162 Захват лямбды — [handler = std::move(s.handler), t = std::move(t)]
164 Вызывает std::move(handler)(std::exception_ptr(), std::move(t))
```

<a id="sym-1617285"></a>

## boost::asio::detail::co_spawn_entry_point::__anonab9eaaf60202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/co_spawn.hpp, строка 188 · function

```
boost::asio::detail::co_spawn_entry_point::__anonab9eaaf60202()
```

Лямбда AST · строки 188–190

```
187 Захват лямбды — [handler = std::move(s.handler), e]
189 Вызывает std::move(handler)(e, T())
```

<a id="sym-1617286"></a>

## boost::asio::detail::co_spawn_entry_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/co_spawn.hpp, строка 194 · function

```
awaitable<awaitable_thread_entry_point,Executor> boost::asio::detail::co_spawn_entry_point(awaitable<void,Executor> *,co_spawn_state<Handler,Executor,Function> s)
```

AST с фрагментами · строки 194–226

```
197 Операция — (void) co_await co_spawn_dispatch{}
199 Записывает в (co_await awaitable_thread_has_context_switched{}) значение false
200 Объявляет — std::exception_ptr e = nullptr;
201 Ветка препроцессора — #if !defined(BOOST_ASIO_NO_EXCEPTIONS)
202   Фрагмент с неоднозначным синтаксисом — try
205 Операция — co_await s.function()
207 Ветка препроцессора — #if !defined(BOOST_ASIO_NO_EXCEPTIONS)
208   Вложенное определение — catch (...)
214 Объявляет — bool switched = (co_await awaitable_thread_has_context_switched{});
215 Если (!switched)
217   Операция — co_await this_coro::throw_if_cancelled(false)
218   Операция — (void) co_await co_spawn_post()
221 Вызывает (dispatch)(s.handler_work.get_executor(), [handler = std::move(s.handler), e]() mutable { std::move(handler)(e); })
```

<a id="sym-1617287"></a>

## boost::asio::detail::co_spawn_entry_point::__anonab9eaaf60302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/co_spawn.hpp, строка 223 · function

```
boost::asio::detail::co_spawn_entry_point::__anonab9eaaf60302()
```

Лямбда AST · строки 223–225

```
222 Захват лямбды — [handler = std::move(s.handler), e]
224 Вызывает std::move(handler)(e)
```

<a id="sym-1617288"></a>

## boost::asio::detail::awaitable_as_function::awaitable_as_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/co_spawn.hpp, строка 232 · function

```
boost::asio::detail::awaitable_as_function::awaitable_as_function(awaitable<T,Executor> && a)
```

AST · строки 232–235

```
233 Инициализирует — : awaitable_(std::move(a))
234 Пустое тело функции.
```

<a id="sym-1617289"></a>

## boost::asio::detail::awaitable_as_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/co_spawn.hpp, строка 237 · function

```
awaitable<T,Executor> boost::asio::detail::awaitable_as_function::operator ()()
```

Возвращает результат std::move с аргументами awaitable_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает std::move(awaitable_)
```

<a id="sym-1617290"></a>

## boost::asio::detail::co_spawn_cancellation_handler::co_spawn_cancellation_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/co_spawn.hpp, строка 250 · function

```
boost::asio::detail::co_spawn_cancellation_handler::co_spawn_cancellation_handler(const Handler &,const Executor & ex)
```

AST · строки 250–256

```
251 Инициализирует — : signal_(detail::allocate_shared<cancellation_signal>( detail::recycling_allocator<cancellation_signal, detail::thread_info_base::cancellation_signal_tag>())), ex_(ex)
255 Пустое тело функции.
```

<a id="sym-1617291"></a>

## boost::asio::detail::co_spawn_cancellation_handler::slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/co_spawn.hpp, строка 258 · function

```
cancellation_slot boost::asio::detail::co_spawn_cancellation_handler::slot()
```

Возвращает результат signal_->slot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает signal_->slot()
```

<a id="sym-1617292"></a>

## boost::asio::detail::co_spawn_cancellation_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/co_spawn.hpp, строка 263 · function

```
void boost::asio::detail::co_spawn_cancellation_handler::operator ()(cancellation_type_t type)
```

AST · строки 263–267

```
265 Объявляет — shared_ptr<cancellation_signal> sig = signal_;
266 Вызывает boost::asio::dispatch(ex_, [sig, type]{ sig->emit(type); })
```

<a id="sym-1617293"></a>

## boost::asio::detail::co_spawn_cancellation_handler::operator ()::__anonab9eaaf60402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/co_spawn.hpp, строка 266 · function

```
boost::asio::detail::co_spawn_cancellation_handler::operator ()::__anonab9eaaf60402
```

Лямбда AST · строки 266–266

```
266 Захват лямбды — [sig, type]
266 Вызывает sig->emit(type)
```

<a id="sym-1617294"></a>

## boost::asio::detail::co_spawn_cancellation_handler::co_spawn_cancellation_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/co_spawn.hpp, строка 285 · function

```
boost::asio::detail::co_spawn_cancellation_handler::co_spawn_cancellation_handler(const Handler &,const Executor &)
```

AST · строки 285–287

```
286 Пустое тело функции.
```

<a id="sym-1617295"></a>

## boost::asio::detail::co_spawn_cancellation_handler::slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/co_spawn.hpp, строка 289 · function

```
cancellation_slot boost::asio::detail::co_spawn_cancellation_handler::slot()
```

Возвращает результат signal_.slot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–292

```
291 Возвращает signal_.slot()
```

<a id="sym-1617296"></a>

## boost::asio::detail::co_spawn_cancellation_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/co_spawn.hpp, строка 294 · function

```
void boost::asio::detail::co_spawn_cancellation_handler::operator ()(cancellation_type_t type)
```

Передаёт управление signal_.emit с аргументами type. Сам вызов записан как отдельная инструкция.

AST · строки 294–297

```
296 Вызывает signal_.emit(type)
```

<a id="sym-1617297"></a>

## boost::asio::detail::initiate_co_spawn::initiate_co_spawn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/co_spawn.hpp, строка 310 · function

```
boost::asio::detail::initiate_co_spawn::initiate_co_spawn(const OtherExecutor & ex)
```

AST · строки 310–313

```
311 Инициализирует — : ex_(ex)
312 Пустое тело функции.
```

<a id="sym-1617298"></a>

## boost::asio::detail::initiate_co_spawn::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/co_spawn.hpp, строка 315 · function

```
executor_type boost::asio::detail::initiate_co_spawn::get_executor() const
```

AST · строки 315–318

```
317 Возвращает ex_
```

<a id="sym-1617299"></a>

## boost::asio::detail::initiate_co_spawn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/co_spawn.hpp, строка 321 · function

```
void boost::asio::detail::initiate_co_spawn::operator ()(Handler && handler,F && f) const
```

AST · строки 321–346

```
323 Операция — typedef result_of_t<F()> awaitable_type;
324 Операция — typedef decay_t<Handler> handler_type;
325 Операция — typedef decay_t<F> function_type;
326 Операция — typedef co_spawn_cancellation_handler< handler_type, Executor> cancel_handler_type;
329 Объявляет — auto slot = boost::asio::get_associated_cancellation_slot(handler);
330 Объявляет — cancel_handler_type* cancel_handler = slot.is_connected() ? &slot.template emplace<cancel_handler_type>(handler, ex_) : nullptr;
334 Объявляет — cancellation_slot proxy_slot( cancel_handler ? cancel_handler->slot() : cancellation_slot());
339 Объявляет — cancellation_state cancel_state(proxy_slot);
341 Объявляет — auto a = (co_spawn_entry_point)(static_cast<awaitable_type*>(nullptr), co_spawn_state<handler_type, Executor, function_type>( std::forward<Handler>(handler), ex_, std::forward<F>(f)));
344 Вызывает awaitable_handler<executor_type, void>(std::move(a), ex_, proxy_slot, cancel_state).launch()
```

<a id="sym-1617300"></a>

## boost::asio::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/co_spawn.hpp, строка 357 · function

```
boost::asio::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,void (std::exception_ptr,T))
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ASIO_IMPL_CO_SPAWN_HPP
```

Границы Ctags · строки 357–369

```
366 Возвращает async_initiate<CompletionToken, void(std::exception_ptr, T)>( detail::initiate_co_spawn<AwaitableExecutor>(AwaitableExecutor(ex)), token, detail::awaitable_as_function<T, AwaitableExecutor>(std::move(a)))
```

<a id="sym-1617301"></a>

## boost::asio::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/co_spawn.hpp, строка 374 · function

```
boost::asio::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,void (std::exception_ptr))
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ASIO_IMPL_CO_SPAWN_HPP
```

Границы Ctags · строки 374–387

```
383 Возвращает async_initiate<CompletionToken, void(std::exception_ptr)>( detail::initiate_co_spawn<AwaitableExecutor>(AwaitableExecutor(ex)), token, detail::awaitable_as_function< void, AwaitableExecutor>(std::move(a)))
```

<a id="sym-1617302"></a>

## boost::asio::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/co_spawn.hpp, строка 392 · function

```
boost::asio::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,void (std::exception_ptr,T))
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ASIO_IMPL_CO_SPAWN_HPP
```

Границы Ctags · строки 392–404

```
402 Возвращает (co_spawn)(ctx.get_executor(), std::move(a), std::forward<CompletionToken>(token))
```

<a id="sym-1617303"></a>

## boost::asio::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/co_spawn.hpp, строка 409 · function

```
boost::asio::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,void (std::exception_ptr))
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ASIO_IMPL_CO_SPAWN_HPP
```

Границы Ctags · строки 409–421

```
419 Возвращает (co_spawn)(ctx.get_executor(), std::move(a), std::forward<CompletionToken>(token))
```

<a id="sym-1617304"></a>

## boost::asio::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/co_spawn.hpp, строка 426 · function

```
boost::asio::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,typename detail::awaitable_signature<result_of_t<F ()>>::type)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ASIO_IMPL_CO_SPAWN_HPP
```

Границы Ctags · строки 426–438

```
433 Возвращает async_initiate<CompletionToken, typename detail::awaitable_signature<result_of_t<F()>>::type>( detail::initiate_co_spawn< typename result_of_t<F()>::executor_type>(ex), token, std::forward<F>(f))
```

<a id="sym-1617305"></a>

## boost::asio::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/co_spawn.hpp, строка 443 · function

```
boost::asio::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,typename detail::awaitable_signature<result_of_t<F ()>>::type)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ASIO_IMPL_CO_SPAWN_HPP
```

Границы Ctags · строки 443–452

```
450 Возвращает (co_spawn)(ctx.get_executor(), std::forward<F>(f), std::forward<CompletionToken>(token))
```

<a id="sym-1617306"></a>

## boost::asio::detail::config_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/config.hpp, строка 31 · function

```
T boost::asio::detail::config_get(const config_service & service,const char * section,const char * key,T default_value,false_type)
```

AST · строки 31–66

```
34 Если (is_unsigned<T>::value)
36   Объявляет — char buf[std::numeric_limits<unsigned long long>::digits10 + 1 /* sign */ + 1 /* partial digit */ + 1 /* NUL */];
38   Если (const char* str = service.get_value(section, key, buf, sizeof(buf)))
40     Объявляет — char* end = nullptr;
41     Записывает в errno значение 0
42     Объявляет — unsigned long long result = std::strtoull(str, &end, 0);
43     Если (errno == ERANGE || result > static_cast<unsigned long long>( (std::numeric_limits<T>::max)()))
46       Вызывает detail::throw_exception(std::out_of_range("config out of range"))
47     Возвращает static_cast<T>(result)
50 Иначе
52   Объявляет — char buf[std::numeric_limits<unsigned long long>::digits10 + 1 /* sign */ + 1 /* partial digit */ + 1 /* NUL */];
54   Если (const char* str = service.get_value(section, key, buf, sizeof(buf)))
56     Объявляет — char* end = nullptr;
57     Записывает в errno значение 0
58     Объявляет — long long result = std::strtoll(str, &end, 0);
59     Если (errno == ERANGE || result < (std::numeric_limits<T>::min)() || result > (std::numeric_limits<T>::max)())
61       Вызывает detail::throw_exception(std::out_of_range("config out of range"))
62     Возвращает static_cast<T>(result)
65 Возвращает default_value
```

<a id="sym-1617307"></a>

## boost::asio::detail::config_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/config.hpp, строка 69 · function

```
T boost::asio::detail::config_get(const config_service & service,const char * section,const char * key,T default_value,true_type)
```

AST · строки 69–84

```
72 Объявляет — char buf[std::numeric_limits<unsigned long long>::digits10 + 1 /* sign */ + 1 /* partial digit */ + 1 /* NUL */];
74 Если (const char* str = service.get_value(section, key, buf, sizeof(buf)))
76   Объявляет — char* end = nullptr;
77   Записывает в errno значение 0
78   Объявляет — unsigned long long result = std::strtoll(str, &end, 0);
79   Если (errno == ERANGE || (result != 0 && result != 1))
80     Вызывает detail::throw_exception(std::out_of_range("config out of range"))
81   Возвращает static_cast<T>(result != 0)
83 Возвращает default_value
```

<a id="sym-1617308"></a>

## boost::asio::config::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/config.hpp, строка 90 · function

```
constraint_t<is_integral<T>::value,T> boost::asio::config::get(const char * section,const char * key,T default_value) const
```

AST · строки 90–94

```
92 Возвращает detail::config_get(service_, section, key, default_value, is_same<T, bool>())
```

<a id="sym-1617309"></a>

## boost::asio::config_service::config_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/config.ipp, строка 32 · function

```
boost::asio::config_service::config_service(execution_context & ctx)
```

AST · строки 32–35

```
33 Инициализирует — : detail::execution_context_service_base<config_service>(ctx)
34 Пустое тело функции.
```

<a id="sym-1617310"></a>

## boost::asio::config_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/config.ipp, строка 37 · function

```
void boost::asio::config_service::shutdown()
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-1617311"></a>

## boost::asio::config_service::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/config.ipp, строка 41 · function

```
const char * boost::asio::config_service::get_value(const char *,const char *,char *,std::size_t) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 41–45

```
44 Возвращает nullptr
```

<a id="sym-1617312"></a>

## boost::asio::detail::config_from_concurrency_hint_service::config_from_concurrency_hint_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/config.ipp, строка 52 · function

```
boost::asio::detail::config_from_concurrency_hint_service::config_from_concurrency_hint_service(execution_context & ctx,int concurrency_hint)
```

AST · строки 52–57

```
54 Инициализирует — : config_service(ctx), concurrency_hint_(concurrency_hint)
56 Пустое тело функции.
```

<a id="sym-1617313"></a>

## boost::asio::detail::config_from_concurrency_hint_service::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/config.ipp, строка 59 · function

```
const char * boost::asio::detail::config_from_concurrency_hint_service::get_value(const char * section,const char * key,char * value,std::size_t value_len) const
```

AST · строки 59–91

```
62 Если (std::strcmp(section, "scheduler") == 0)
64   Если (std::strcmp(key, "concurrency_hint") == 0)
66     Вызывает std::snprintf(value, value_len, "%d", BOOST_ASIO_CONCURRENCY_HINT_IS_SPECIAL(concurrency_hint_) ? 1 : concurrency_hint_)
69     Возвращает value
71   Иначе
71     Если (std::strcmp(key, "locking") == 0)
73       Возвращает BOOST_ASIO_CONCURRENCY_HINT_IS_LOCKING( SCHEDULER, concurrency_hint_) ? "1" : "0"
77 Иначе
77   Если (std::strcmp(section, "reactor") == 0)
79     Если (std::strcmp(key, "io_locking") == 0)
81       Возвращает BOOST_ASIO_CONCURRENCY_HINT_IS_LOCKING( REACTOR_IO, concurrency_hint_) ? "1" : "0"
84     Иначе
84       Если (std::strcmp(key, "registration_locking") == 0)
86         Возвращает BOOST_ASIO_CONCURRENCY_HINT_IS_LOCKING( REACTOR_REGISTRATION, concurrency_hint_) ? "1" : "0"
90 Возвращает nullptr
```

<a id="sym-1617314"></a>

## boost::asio::config_from_concurrency_hint::config_from_concurrency_hint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/config.ipp, строка 99 · function

```
boost::asio::config_from_concurrency_hint::config_from_concurrency_hint()
```

AST · строки 99–102

```
100 Инициализирует — : concurrency_hint_(BOOST_ASIO_CONCURRENCY_HINT_DEFAULT)
101 Пустое тело функции.
```

<a id="sym-1617315"></a>

## boost::asio::config_from_concurrency_hint::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/config.ipp, строка 104 · function

```
void boost::asio::config_from_concurrency_hint::make(execution_context & ctx) const
```

AST · строки 104–109

```
106 Операция — (void)make_service<detail::config_from_concurrency_hint_service>(ctx, concurrency_hint_ == 1 ? BOOST_ASIO_CONCURRENCY_HINT_1 : concurrency_hint_)
```

<a id="sym-1617316"></a>

## boost::asio::detail::config_from_string_service::config_from_string_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/config.ipp, строка 116 · function

```
boost::asio::detail::config_from_string_service::config_from_string_service(execution_context & ctx,std::string s,std::string prefix)
```

AST · строки 116–244

```
118 Инициализирует — : config_service(ctx), string_(static_cast<std::string&&>(s)), prefix_(static_cast<std::string&&>(prefix))
122 Объявляет — enum { expecting_key, key, expecting_equals, expecting_value, value, expecting_eol } state = expecting_key;
131 Объявляет — std::pair<const char*, const char*> entry{};
133 Перебор — for (char& c : string_)
135   Выбор ветви — switch (state)
137     Ветка expecting_key
138       Выбор ветви — switch (c)
140         Ветка ' '
140         Ветка '\t'
140         Ветка '\n'
141           Выходит из ближайшего цикла или switch — break;
142         Ветка '#'
143           Записывает в state значение expecting_eol
144           Выходит из ближайшего цикла или switch — break;
145         Ветка default
146           Записывает в entry.first значение &c
147           Записывает в state значение key
148           Выходит из ближайшего цикла или switch — break;
150       Выходит из ближайшего цикла или switch — break;
151     Ветка key
152       Выбор ветви — switch (c)
154         Ветка ' '
154         Ветка '\t'
155           Записывает в c значение 0
156           Записывает в state значение expecting_equals
157           Выходит из ближайшего цикла или switch — break;
158         Ветка '='
159           Записывает в c значение 0
160           Записывает в state значение expecting_value
161           Выходит из ближайшего цикла или switch — break;
162         Ветка '\n'
163           Записывает в entry.first значение nullptr
164           Записывает в state значение expecting_key
165           Выходит из ближайшего цикла или switch — break;
166         Ветка '#'
167           Записывает в entry.first значение nullptr
168           Записывает в state значение expecting_eol
169           Выходит из ближайшего цикла или switch — break;
170         Ветка default
171           Выходит из ближайшего цикла или switch — break;
173       Выходит из ближайшего цикла или switch — break;
174     Ветка expecting_equals
175       Выбор ветви — switch (c)
177         Ветка ' '
177         Ветка '\t'
178           Выходит из ближайшего цикла или switch — break;
179         Ветка '='
180           Записывает в state значение expecting_value
181           Выходит из ближайшего цикла или switch — break;
182         Ветка '\n'
183           Записывает в entry.first значение nullptr
184           Записывает в state значение expecting_key
185           Выходит из ближайшего цикла или switch — break;
186         Ветка default
187           Записывает в entry.first значение nullptr
188           Записывает в state значение expecting_eol
189           Выходит из ближайшего цикла или switch — break;
191       Выходит из ближайшего цикла или switch — break;
192     Ветка expecting_value
193       Выбор ветви — switch (c)
195         Ветка ' '
195         Ветка '\t'
196           Выходит из ближайшего цикла или switch — break;
197         Ветка '\n'
198           Записывает в entry.first значение nullptr
199           Записывает в state значение expecting_key
200           Выходит из ближайшего цикла или switch — break;
201         Ветка '#'
202           Записывает в entry.first значение nullptr
203           Записывает в state значение expecting_eol
204           Выходит из ближайшего цикла или switch — break;
205         Ветка default
206           Записывает в entry.second значение &c
207           Записывает в state значение value
208           Выходит из ближайшего цикла или switch — break;
210       Выходит из ближайшего цикла или switch — break;
211     Ветка value
212       Выбор ветви — switch (c)
214         Ветка '\n'
215           Записывает в c значение 0
216           Вызывает entries_.push_back(entry)
217           Записывает в entry.first значение entry.second = nullptr
218           Записывает в state значение expecting_key
219           Выходит из ближайшего цикла или switch — break;
220         Ветка '#'
221           Записывает в c значение 0
222           Вызывает entries_.push_back(entry)
223           Записывает в entry.first значение entry.second = nullptr
224           Записывает в state значение expecting_eol
225           Выходит из ближайшего цикла или switch — break;
226         Ветка default
227           Выходит из ближайшего цикла или switch — break;
229       Выходит из ближайшего цикла или switch — break;
230     Ветка expecting_eol
231       Выбор ветви — switch (c)
233         Ветка '\n'
234           Записывает в state значение expecting_key
235           Выходит из ближайшего цикла или switch — break;
236         Ветка default
237           Выходит из ближайшего цикла или switch — break;
239       Выходит из ближайшего цикла или switch — break;
242 Если (entry.first && entry.second)
243   Вызывает entries_.push_back(entry)
```

<a id="sym-1617317"></a>

## boost::asio::detail::config_from_string_service::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/config.ipp, строка 246 · function

```
const char * boost::asio::detail::config_from_string_service::get_value(const char * section,const char * key,char *,std::size_t) const
```

AST · строки 246–263

```
249 Объявляет — std::string entry_key;
250 Вызывает entry_key.reserve(prefix_.length() + 1 + std::strlen(section) + 1 + std::strlen(key) + 1)
253 Вызывает entry_key.append(prefix_)
254 Если (!entry_key.empty())
255   Вызывает entry_key.append(".")
256 Вызывает entry_key.append(section)
257 Вызывает entry_key.append(".")
258 Вызывает entry_key.append(key)
259 Перебор — for (const std::pair<const char*, const char*>& entry : entries_)
260   Если (entry_key == entry.first)
261     Возвращает entry.second
262 Возвращает nullptr
```

<a id="sym-1617318"></a>

## boost::asio::config_from_string::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/config.ipp, строка 273 · function

```
void boost::asio::config_from_string::make(execution_context & ctx) const
```

AST · строки 273–276

```
275 Операция — (void)make_service<detail::config_from_string_service>(ctx, string_, prefix_)
```

<a id="sym-1617319"></a>

## boost::asio::detail::config_from_env_service::config_from_env_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/config.ipp, строка 288 · function

```
boost::asio::detail::config_from_env_service::config_from_env_service(execution_context & ctx,std::string prefix)
```

AST · строки 288–293

```
290 Инициализирует — : config_service(ctx), prefix_(static_cast<std::string&&>(prefix))
292 Пустое тело функции.
```

<a id="sym-1617320"></a>

## boost::asio::detail::config_from_env_service::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/config.ipp, строка 295 · function

```
const char * boost::asio::detail::config_from_env_service::get_value(const char * section,const char * key,char *,std::size_t) const
```

AST · строки 295–311

```
298 Объявляет — std::string env_var;
299 Вызывает env_var.reserve(prefix_.length() + 1 + std::strlen(section) + 1 + std::strlen(key) + 1)
302 Вызывает env_var.append(prefix_)
303 Если (!env_var.empty())
304   Вызывает env_var.append("_")
305 Вызывает env_var.append(section)
306 Вызывает env_var.append("_")
307 Вызывает env_var.append(key)
308 Перебор — for (char& c : env_var)
309   Записывает в c значение static_cast<char>(std::toupper(static_cast<unsigned char>(c)))
310 Возвращает std::getenv(env_var.c_str())
```

<a id="sym-1617321"></a>

## boost::asio::config_from_env::config_from_env

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/config.ipp, строка 323 · function

```
boost::asio::config_from_env::config_from_env()
```

AST · строки 323–326

```
324 Инициализирует — : prefix_("asio")
325 Пустое тело функции.
```

<a id="sym-1617322"></a>

## boost::asio::config_from_env::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/config.ipp, строка 328 · function

```
void boost::asio::config_from_env::make(execution_context & ctx) const
```

AST · строки 328–331

```
330 Операция — (void)make_service<detail::config_from_env_service>(ctx, prefix_)
```

<a id="sym-1617323"></a>

## boost::asio::detail::deref_connect_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect.hpp, строка 39 · function

```
Protocol::endpoint boost::asio::detail::deref_connect_result(Iterator iter,boost::system::error_code & ec)
```

AST с фрагментами · строки 39–43

```
42 Возвращает ec ? typename Protocol::endpoint() : *iter
```

<a id="sym-1617324"></a>

## boost::asio::detail::call_connect_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect.hpp, строка 46 · function

```
Iterator boost::asio::detail::call_connect_condition(ConnectCondition & connect_condition,const boost::system::error_code & ec,Iterator next,Iterator end,constraint_t<is_same<result_of_t<ConnectCondition (boost::system::error_code,Iterator)>,Iterator>::value>=0)
```

AST · строки 46–58

```
55 Если (next != end)
56   Возвращает connect_condition(ec, next)
57 Возвращает end
```

<a id="sym-1617325"></a>

## boost::asio::detail::call_connect_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect.hpp, строка 61 · function

```
Iterator boost::asio::detail::call_connect_condition(ConnectCondition & connect_condition,const boost::system::error_code & ec,Iterator next,Iterator end,constraint_t<is_same<result_of_t<ConnectCondition (boost::system::error_code,decltype(* declval<Iterator> ()) )>,bool>::value>=0)
```

AST · строки 61–75

```
71 Цикл — for (;next != end; ++next)
72   Если (connect_condition(ec, *next))
73     Возвращает next
74 Возвращает end
```

<a id="sym-1617326"></a>

## boost::asio::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect.hpp, строка 79 · function

```
Protocol::endpoint boost::asio::connect(basic_socket<Protocol,Executor> & s,const EndpointSequence & endpoints,constraint_t<is_endpoint_sequence<EndpointSequence>::value>)
```

AST · строки 79–89

```
85 Объявляет — boost::system::error_code ec;
86 Объявляет — typename Protocol::endpoint result = connect(s, endpoints, ec);
87 Вызывает boost::asio::detail::throw_error(ec, "connect")
88 Возвращает result
```

<a id="sym-1617327"></a>

## boost::asio::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect.hpp, строка 92 · function

```
Protocol::endpoint boost::asio::connect(basic_socket<Protocol,Executor> & s,const EndpointSequence & endpoints,boost::system::error_code & ec,constraint_t<is_endpoint_sequence<EndpointSequence>::value>)
```

AST · строки 92–101

```
98 Возвращает detail::deref_connect_result<Protocol>( connect(s, endpoints.begin(), endpoints.end(), detail::default_connect_condition(), ec), ec)
```

<a id="sym-1617328"></a>

## boost::asio::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect.hpp, строка 104 · function

```
Iterator boost::asio::connect(basic_socket<Protocol,Executor> & s,Iterator begin,Iterator end)
```

AST · строки 104–111

```
107 Объявляет — boost::system::error_code ec;
108 Объявляет — Iterator result = connect(s, begin, end, ec);
109 Вызывает boost::asio::detail::throw_error(ec, "connect")
110 Возвращает result
```

<a id="sym-1617329"></a>

## boost::asio::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect.hpp, строка 114 · function

```
Iterator boost::asio::connect(basic_socket<Protocol,Executor> & s,Iterator begin,Iterator end,boost::system::error_code & ec)
```

AST · строки 114–118

```
117 Возвращает connect(s, begin, end, detail::default_connect_condition(), ec)
```

<a id="sym-1617330"></a>

## boost::asio::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect.hpp, строка 122 · function

```
Protocol::endpoint boost::asio::connect(basic_socket<Protocol,Executor> & s,const EndpointSequence & endpoints,ConnectCondition connect_condition,constraint_t<is_endpoint_sequence<EndpointSequence>::value>,constraint_t<is_connect_condition<ConnectCondition,decltype(declval<const EndpointSequence &> ().begin ()) >::value>)
```

AST · строки 122–137

```
132 Объявляет — boost::system::error_code ec;
133 Объявляет — typename Protocol::endpoint result = connect( s, endpoints, connect_condition, ec);
135 Вызывает boost::asio::detail::throw_error(ec, "connect")
136 Возвращает result
```

<a id="sym-1617331"></a>

## boost::asio::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect.hpp, строка 141 · function

```
Protocol::endpoint boost::asio::connect(basic_socket<Protocol,Executor> & s,const EndpointSequence & endpoints,ConnectCondition connect_condition,boost::system::error_code & ec,constraint_t<is_endpoint_sequence<EndpointSequence>::value>,constraint_t<is_connect_condition<ConnectCondition,decltype(declval<const EndpointSequence &> ().begin ()) >::value>)
```

AST · строки 141–155

```
152 Возвращает detail::deref_connect_result<Protocol>( connect(s, endpoints.begin(), endpoints.end(), connect_condition, ec), ec)
```

<a id="sym-1617332"></a>

## boost::asio::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect.hpp, строка 159 · function

```
Iterator boost::asio::connect(basic_socket<Protocol,Executor> & s,Iterator begin,Iterator end,ConnectCondition connect_condition,constraint_t<is_connect_condition<ConnectCondition,Iterator>::value>)
```

AST · строки 159–169

```
165 Объявляет — boost::system::error_code ec;
166 Объявляет — Iterator result = connect(s, begin, end, connect_condition, ec);
167 Вызывает boost::asio::detail::throw_error(ec, "connect")
168 Возвращает result
```

<a id="sym-1617333"></a>

## boost::asio::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect.hpp, строка 173 · function

```
Iterator boost::asio::connect(basic_socket<Protocol,Executor> & s,Iterator begin,Iterator end,ConnectCondition connect_condition,boost::system::error_code & ec,constraint_t<is_connect_condition<ConnectCondition,Iterator>::value>)
```

AST · строки 173–200

```
180 Записывает в ec значение boost::system::error_code()
182 Цикл — for (Iterator iter = begin; iter != end; ++iter)
184   Записывает в iter значение (detail::call_connect_condition(connect_condition, ec, iter, end))
185   Если (iter != end)
187     Вызывает s.close(ec)
188     Вызывает s.connect(*iter, ec)
189     Если (!ec)
190       Возвращает iter
192   Иначе
193     Выходит из ближайшего цикла или switch — break;
196 Если (!ec)
197   Записывает в ec значение boost::asio::error::not_found
199 Возвращает end
```

<a id="sym-1617334"></a>

## boost::asio::detail::base_from_connect_condition::base_from_connect_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect.hpp, строка 209 · function

```
boost::asio::detail::base_from_connect_condition::base_from_connect_condition(const ConnectCondition & connect_condition)
```

AST · строки 209–213

```
211 Инициализирует — : connect_condition_(connect_condition)
212 Пустое тело функции.
```

<a id="sym-1617335"></a>

## boost::asio::detail::base_from_connect_condition::check_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect.hpp, строка 216 · function

```
void boost::asio::detail::base_from_connect_condition::check_condition(const boost::system::error_code & ec,Iterator & iter,Iterator & end)
```

AST · строки 216–220

```
219 Записывает в iter значение detail::call_connect_condition(connect_condition_, ec, iter, end)
```

<a id="sym-1617336"></a>

## boost::asio::detail::base_from_connect_condition::base_from_connect_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect.hpp, строка 232 · function

```
boost::asio::detail::base_from_connect_condition::base_from_connect_condition(const default_connect_condition &)
```

AST · строки 232–234

```
233 Пустое тело функции.
```

<a id="sym-1617337"></a>

## boost::asio::detail::base_from_connect_condition::check_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect.hpp, строка 237 · function

```
void boost::asio::detail::base_from_connect_condition::check_condition(const boost::system::error_code &,Iterator &,Iterator &)
```

AST · строки 237–239

```
238 Пустое тело функции.
```

<a id="sym-1617338"></a>

## boost::asio::detail::range_connect_op::range_connect_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect.hpp, строка 249 · function

```
boost::asio::detail::range_connect_op::range_connect_op(basic_socket<Protocol,Executor> & sock,const EndpointSequence & endpoints,const ConnectCondition & connect_condition,RangeConnectHandler & handler)
```

AST · строки 249–262

```
253 Инициализирует — : base_from_cancellation_state<RangeConnectHandler>( handler, enable_partial_cancellation()), base_from_connect_condition<ConnectCondition>(connect_condition), socket_(sock), endpoints_(endpoints), index_(0), start_(0), handler_(static_cast<RangeConnectHandler&&>(handler))
261 Пустое тело функции.
```

<a id="sym-1617339"></a>

## boost::asio::detail::range_connect_op::range_connect_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect.hpp, строка 264 · function

```
boost::asio::detail::range_connect_op::range_connect_op(const range_connect_op & other)
```

AST · строки 264–273

```
265 Инициализирует — : base_from_cancellation_state<RangeConnectHandler>(other), base_from_connect_condition<ConnectCondition>(other), socket_(other.socket_), endpoints_(other.endpoints_), index_(other.index_), start_(other.start_), handler_(other.handler_)
272 Пустое тело функции.
```

<a id="sym-1617340"></a>

## boost::asio::detail::range_connect_op::range_connect_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect.hpp, строка 275 · function

```
boost::asio::detail::range_connect_op::range_connect_op(range_connect_op && other)
```

AST · строки 275–286

```
276 Инициализирует — : base_from_cancellation_state<RangeConnectHandler>( static_cast<base_from_cancellation_state<RangeConnectHandler>&&>( other)), base_from_connect_condition<ConnectCondition>(other), socket_(other.socket_), endpoints_(other.endpoints_), index_(other.index_), start_(other.start_), handler_(static_cast<RangeConnectHandler&&>(other.handler_))
285 Пустое тело функции.
```

<a id="sym-1617341"></a>

## boost::asio::detail::range_connect_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect.hpp, строка 288 · function

```
void boost::asio::detail::range_connect_op::operator ()(boost::system::error_code ec,int start=0)
```

AST · строки 288–293

```
290 Вызывает this->process(ec, start, const_cast<const EndpointSequence&>(endpoints_).begin(), const_cast<const EndpointSequence&>(endpoints_).end())
```

<a id="sym-1617342"></a>

## boost::asio::detail::range_connect_op::process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect.hpp, строка 297 · function

```
void boost::asio::detail::range_connect_op::process(boost::system::error_code ec,int start,Iterator begin,Iterator end)
```

AST с фрагментами · строки 297–359

```
300 Объявляет — Iterator iter = begin;
301 Вызывает std::advance(iter, index_)
303 Выбор ветви — switch (start_ = start)
305   Ветка 1
306     Цикл — for (;;)
308       Вызывает this->check_condition(ec, iter, end)
309       Записывает в index_ значение std::distance(begin, iter)
311       Если (iter != end)
313         Вызывает socket_.close(ec)
314         Вызывает BOOST_ASIO_HANDLER_LOCATION((__FILE__, __LINE__, "async_connect"))
315         Вызывает socket_.async_connect(*iter, static_cast<range_connect_op&&>(*this))
317         Завершает вызов без значения
320       Если (start)
322         Записывает в ec значение boost::asio::error::not_found
323         Вызывает BOOST_ASIO_HANDLER_LOCATION((__FILE__, __LINE__, "async_connect"))
324         Вызывает boost::asio::post(socket_.get_executor(), detail::bind_handler( static_cast<range_connect_op&&>(*this), ec))
327         Завершает вызов без значения
330       Ветка default
332         Если (iter == end)
333           Выходит из ближайшего цикла или switch — break;
335         Если (!socket_.is_open())
337           Записывает в ec значение boost::asio::error::operation_aborted
338           Выходит из ближайшего цикла или switch — break;
341         Если (!ec)
342           Выходит из ближайшего цикла или switch — break;
344         Если (this->cancelled() != cancellation_type::none)
346           Записывает в ec значение boost::asio::error::operation_aborted
347           Выходит из ближайшего цикла или switch — break;
350         Операция — ++iter
351         Операция — ++index_
354     Вызывает static_cast<RangeConnectHandler&&>(handler_)( static_cast<const boost::system::error_code&>(ec), static_cast<const typename Protocol::endpoint&>( ec || iter == end ? typename Protocol::endpoint() : *iter))
```

<a id="sym-1617343"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect.hpp, строка 370 · function

```
bool boost::asio::detail::asio_handler_is_continuation(range_connect_op<Protocol,Executor,EndpointSequence,ConnectCondition,RangeConnectHandler> * this_handler)
```

Возвращает результат boost_asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 370–376

```
374 Возвращает boost_asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-1617344"></a>

## boost::asio::detail::initiate_async_range_connect::initiate_async_range_connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect.hpp, строка 384 · function

```
boost::asio::detail::initiate_async_range_connect::initiate_async_range_connect(basic_socket<Protocol,Executor> & s)
```

AST · строки 384–387

```
385 Инициализирует — : socket_(s)
386 Пустое тело функции.
```

<a id="sym-1617345"></a>

## boost::asio::detail::initiate_async_range_connect::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect.hpp, строка 389 · function

```
executor_type boost::asio::detail::initiate_async_range_connect::get_executor() const
```

Возвращает результат socket_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 389–392

```
391 Возвращает socket_.get_executor()
```

<a id="sym-1617346"></a>

## boost::asio::detail::initiate_async_range_connect::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect.hpp, строка 396 · function

```
void boost::asio::detail::initiate_async_range_connect::operator ()(RangeConnectHandler && handler,const EndpointSequence & endpoints,const ConnectCondition & connect_condition) const
```

AST с фрагментами · строки 396–410

```
403 Фрагмент с неоднозначным синтаксисом — BOOST_ASIO_RANGE_CONNECT_HANDLER_CHECK(RangeConnectHandler, handler, typename Protocol::endpoint)
404 Операция — type_check
406 Объявляет — non_const_lvalue<RangeConnectHandler> handler2(handler);
407 Вызывает range_connect_op<Protocol, Executor, EndpointSequence, ConnectCondition, decay_t<RangeConnectHandler>>(socket_, endpoints, connect_condition, handler2.value)(boost::system::error_code(), 1)
```

<a id="sym-1617347"></a>

## boost::asio::detail::iterator_connect_op::iterator_connect_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect.hpp, строка 423 · function

```
boost::asio::detail::iterator_connect_op::iterator_connect_op(basic_socket<Protocol,Executor> & sock,const Iterator & begin,const Iterator & end,const ConnectCondition & connect_condition,IteratorConnectHandler & handler)
```

AST · строки 423–436

```
427 Инициализирует — : base_from_cancellation_state<IteratorConnectHandler>( handler, enable_partial_cancellation()), base_from_connect_condition<ConnectCondition>(connect_condition), socket_(sock), iter_(begin), end_(end), start_(0), handler_(static_cast<IteratorConnectHandler&&>(handler))
435 Пустое тело функции.
```

<a id="sym-1617348"></a>

## boost::asio::detail::iterator_connect_op::iterator_connect_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect.hpp, строка 438 · function

```
boost::asio::detail::iterator_connect_op::iterator_connect_op(const iterator_connect_op & other)
```

AST · строки 438–447

```
439 Инициализирует — : base_from_cancellation_state<IteratorConnectHandler>(other), base_from_connect_condition<ConnectCondition>(other), socket_(other.socket_), iter_(other.iter_), end_(other.end_), start_(other.start_), handler_(other.handler_)
446 Пустое тело функции.
```

<a id="sym-1617349"></a>

## boost::asio::detail::iterator_connect_op::iterator_connect_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect.hpp, строка 449 · function

```
boost::asio::detail::iterator_connect_op::iterator_connect_op(iterator_connect_op && other)
```

AST · строки 449–460

```
450 Инициализирует — : base_from_cancellation_state<IteratorConnectHandler>( static_cast<base_from_cancellation_state<IteratorConnectHandler>&&>( other)), base_from_connect_condition<ConnectCondition>(other), socket_(other.socket_), iter_(other.iter_), end_(other.end_), start_(other.start_), handler_(static_cast<IteratorConnectHandler&&>(other.handler_))
459 Пустое тело функции.
```

<a id="sym-1617350"></a>

## boost::asio::detail::iterator_connect_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect.hpp, строка 462 · function

```
void boost::asio::detail::iterator_connect_op::operator ()(boost::system::error_code ec,int start=0)
```

AST · строки 462–517

```
464 Выбор ветви — switch (start_ = start)
466   Ветка 1
467     Цикл — for (;;)
469       Вызывает this->check_condition(ec, iter_, end_)
471       Если (iter_ != end_)
473         Вызывает socket_.close(ec)
474         Вызывает BOOST_ASIO_HANDLER_LOCATION((__FILE__, __LINE__, "async_connect"))
475         Вызывает socket_.async_connect(*iter_, static_cast<iterator_connect_op&&>(*this))
477         Завершает вызов без значения
480       Если (start)
482         Записывает в ec значение boost::asio::error::not_found
483         Вызывает BOOST_ASIO_HANDLER_LOCATION((__FILE__, __LINE__, "async_connect"))
484         Вызывает boost::asio::post(socket_.get_executor(), detail::bind_handler( static_cast<iterator_connect_op&&>(*this), ec))
487         Завершает вызов без значения
490       Ветка default
492         Если (iter_ == end_)
493           Выходит из ближайшего цикла или switch — break;
495         Если (!socket_.is_open())
497           Записывает в ec значение boost::asio::error::operation_aborted
498           Выходит из ближайшего цикла или switch — break;
501         Если (!ec)
502           Выходит из ближайшего цикла или switch — break;
504         Если (this->cancelled() != cancellation_type::none)
506           Записывает в ec значение boost::asio::error::operation_aborted
507           Выходит из ближайшего цикла или switch — break;
510         Операция — ++iter_
513     Вызывает static_cast<IteratorConnectHandler&&>(handler_)( static_cast<const boost::system::error_code&>(ec), static_cast<const Iterator&>(iter_))
```

<a id="sym-1617351"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect.hpp, строка 529 · function

```
bool boost::asio::detail::asio_handler_is_continuation(iterator_connect_op<Protocol,Executor,Iterator,ConnectCondition,IteratorConnectHandler> * this_handler)
```

Возвращает результат boost_asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 529–535

```
533 Возвращает boost_asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-1617352"></a>

## boost::asio::detail::initiate_async_iterator_connect::initiate_async_iterator_connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect.hpp, строка 543 · function

```
boost::asio::detail::initiate_async_iterator_connect::initiate_async_iterator_connect(basic_socket<Protocol,Executor> & s)
```

AST · строки 543–547

```
545 Инициализирует — : socket_(s)
546 Пустое тело функции.
```

<a id="sym-1617353"></a>

## boost::asio::detail::initiate_async_iterator_connect::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect.hpp, строка 549 · function

```
executor_type boost::asio::detail::initiate_async_iterator_connect::get_executor() const
```

Возвращает результат socket_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 549–552

```
551 Возвращает socket_.get_executor()
```

<a id="sym-1617354"></a>

## boost::asio::detail::initiate_async_iterator_connect::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect.hpp, строка 556 · function

```
void boost::asio::detail::initiate_async_iterator_connect::operator ()(IteratorConnectHandler && handler,Iterator begin,Iterator end,const ConnectCondition & connect_condition) const
```

AST с фрагментами · строки 556–570

```
563 Вызывает BOOST_ASIO_ITERATOR_CONNECT_HANDLER_CHECK( IteratorConnectHandler, handler, Iterator)
564 Операция — type_check
566 Объявляет — non_const_lvalue<IteratorConnectHandler> handler2(handler);
567 Вызывает iterator_connect_op<Protocol, Executor, Iterator, ConnectCondition, decay_t<IteratorConnectHandler>>(socket_, begin, end, connect_condition, handler2.value)(boost::system::error_code(), 1)
```

<a id="sym-1617355"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect.hpp, строка 589 · function

```
Associator<RangeConnectHandler,DefaultCandidate>::type boost::asio::associator::get(const detail::range_connect_op<Protocol,Executor,EndpointSequence,ConnectCondition,RangeConnectHandler> & h)
```

AST · строки 589–594

```
593 Возвращает Associator<RangeConnectHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1617356"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect.hpp, строка 596 · function

```
auto boost::asio::associator::get(const detail::range_connect_op<Protocol,Executor,EndpointSequence,ConnectCondition,RangeConnectHandler> & h,const DefaultCandidate & c)
```

AST · строки 596–606

```
604 Возвращает Associator<RangeConnectHandler, DefaultCandidate>::get( h.handler_, c)
```

<a id="sym-1617357"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect.hpp, строка 620 · function

```
Associator<IteratorConnectHandler,DefaultCandidate>::type boost::asio::associator::get(const detail::iterator_connect_op<Protocol,Executor,Iterator,ConnectCondition,IteratorConnectHandler> & h)
```

AST · строки 620–625

```
623 Возвращает Associator<IteratorConnectHandler, DefaultCandidate>::get( h.handler_)
```

<a id="sym-1617358"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect.hpp, строка 627 · function

```
auto boost::asio::associator::get(const detail::iterator_connect_op<Protocol,Executor,Iterator,ConnectCondition,IteratorConnectHandler> & h,const DefaultCandidate & c)
```

AST · строки 627–637

```
635 Возвращает Associator<IteratorConnectHandler, DefaultCandidate>::get( h.handler_, c)
```

<a id="sym-1617359"></a>

## boost::asio::connect_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect_pipe.hpp, строка 31 · function

```
void boost::asio::connect_pipe(basic_readable_pipe<Executor1> & read_end,basic_writable_pipe<Executor2> & write_end)
```

AST · строки 31–37

```
34 Объявляет — boost::system::error_code ec;
35 Вызывает boost::asio::connect_pipe(read_end, write_end, ec)
36 Вызывает boost::asio::detail::throw_error(ec, "connect_pipe")
```

<a id="sym-1617360"></a>

## boost::asio::connect_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect_pipe.hpp, строка 40 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::connect_pipe(basic_readable_pipe<Executor1> & read_end,basic_writable_pipe<Executor2> & write_end,boost::system::error_code & ec)
```

AST · строки 40–66

```
43 Объявляет — detail::native_pipe_handle p[2];
44 Вызывает detail::create_pipe(p, ec)
45 Если (ec)
46   Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
48 Вызывает read_end.assign(p[0], ec)
49 Если (ec)
51   Вызывает detail::close_pipe(p[0])
52   Вызывает detail::close_pipe(p[1])
53   Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
56 Вызывает write_end.assign(p[1], ec)
57 Если (ec)
59   Объявляет — boost::system::error_code temp_ec;
60   Вызывает read_end.close(temp_ec)
61   Вызывает detail::close_pipe(p[1])
62   Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
65 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1617361"></a>

## boost::asio::detail::create_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect_pipe.ipp, строка 46 · function

```
void boost::asio::detail::create_pipe(native_pipe_handle p[2],boost::system::error_code & ec)
```

AST с фрагментами · строки 46–130

```
48 Ветка препроцессора — #if defined(BOOST_ASIO_HAS_IOCP)
49   Объявляет — using namespace std;
51   Объявляет — static long counter1 = 0;
52   Объявляет — static long counter2 = 0;
54   Объявляет — long n1 = ::InterlockedIncrement(&counter1);
55   Объявляет — long n2 = (static_cast<unsigned long>(n1) % 0x10000000) == 0 ? ::InterlockedIncrement(&counter2) : ::InterlockedExchangeAdd(&counter2, 0);
59   Объявляет — wchar_t pipe_name[128];
60   Ветка препроцессора — #if defined(BOOST_ASIO_HAS_SECURE_RTL)
61     Вызывает swprintf_s( #else // defined(BOOST_ASIO_HAS_SECURE_RTL) _snwprintf( #endif // defined(BOOST_ASIO_HAS_SECURE_RTL) pipe_name, 128, L"\\\\.\\pipe\\asio-A0812896-741A-484D-AF23-BE51BF620E22-%u-%ld-%ld", static_cast<unsigned int>(::GetCurrentProcessId()), n1, n2)
69     Записывает в p[0] значение ::CreateNamedPipeW(pipe_name, PIPE_ACCESS_INBOUND | FILE_FLAG_OVERLAPPED, 0, 1, 8192, 8192, 0, 0)
73     Если (p[0] == INVALID_HANDLE_VALUE)
75       Объявляет — DWORD last_error = ::GetLastError();
76       Вызывает ec.assign(last_error, boost::asio::error::get_system_category())
77       Завершает вызов без значения
80     Записывает в p[1] значение ::CreateFileW(pipe_name, GENERIC_WRITE, 0, 0, OPEN_EXISTING, FILE_FLAG_OVERLAPPED, 0)
83     Если (p[1] == INVALID_HANDLE_VALUE)
85       Объявляет — DWORD last_error = ::GetLastError();
86       Вызывает ::CloseHandle(p[0])
87       Вызывает ec.assign(last_error, boost::asio::error::get_system_category())
88       Завершает вызов без значения
91     Ветка препроцессора — # if _WIN32_WINNT >= 0x601
92       Объявляет — unsigned char nonce[16];
93       Если (::BCryptGenRandom(0, nonce, sizeof(nonce), BCRYPT_USE_SYSTEM_PREFERRED_RNG) != 0)
96         Записывает в ec значение boost::asio::error::connection_aborted
97         Вызывает ::CloseHandle(p[0])
98         Вызывает ::CloseHandle(p[1])
99         Завершает вызов без значения
102       Объявляет — DWORD bytes_written = 0;
103       Объявляет — BOOL ok = ::WriteFile(p[1], nonce, sizeof(nonce), &bytes_written, 0);
104       Если (!ok || bytes_written != sizeof(nonce))
106         Записывает в ec значение boost::asio::error::connection_aborted
107         Вызывает ::CloseHandle(p[0])
108         Вызывает ::CloseHandle(p[1])
109         Завершает вызов без значения
112       Объявляет — unsigned char nonce_check[sizeof(nonce)];
113       Объявляет — DWORD bytes_read = 0;
114       Записывает в ok значение ::ReadFile(p[0], nonce_check, sizeof(nonce), &bytes_read, 0)
115       Если (!ok || bytes_read != sizeof(nonce) || memcmp(nonce, nonce_check, sizeof(nonce)) != 0)
118         Записывает в ec значение boost::asio::error::connection_aborted
119         Вызывает ::CloseHandle(p[0])
120         Вызывает ::CloseHandle(p[1])
121         Завершает вызов без значения
125     Вызывает boost::asio::error::clear(ec)
126     Ветка препроцессора — #else // defined(BOOST_ASIO_HAS_IOCP)
127       Объявляет — int result = ::pipe(p);
128       Вызывает detail::descriptor_ops::get_last_error(ec, result != 0)
```

<a id="sym-1617362"></a>

## boost::asio::detail::close_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/connect_pipe.ipp, строка 132 · function

```
void boost::asio::detail::close_pipe(native_pipe_handle p)
```

AST · строки 132–141

```
134 Ветка препроцессора — #if defined(BOOST_ASIO_HAS_IOCP)
135   Вызывает ::CloseHandle(p)
136   Ветка препроцессора — #else // defined(BOOST_ASIO_HAS_IOCP)
137     Объявляет — boost::system::error_code ignored_ec;
138     Объявляет — detail::descriptor_ops::state_type state = 0;
139     Вызывает detail::descriptor_ops::close(p, state, ignored_ec)
```

<a id="sym-1617363"></a>

## boost::asio::detail::consign_handler::consign_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/consign.hpp, строка 40 · function

```
boost::asio::detail::consign_handler::consign_handler(H && handler,std::tuple<Values...> values)
```

AST · строки 40–44

```
41 Инициализирует — : handler_(static_cast<H&&>(handler)), values_(static_cast<std::tuple<Values...>&&>(values))
43 Пустое тело функции.
```

<a id="sym-1617364"></a>

## boost::asio::detail::consign_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/consign.hpp, строка 47 · function

```
void boost::asio::detail::consign_handler::operator ()(Args &&...args)
```

AST · строки 47–50

```
49 Вызывает static_cast<Handler&&>(handler_)(static_cast<Args&&>(args)...)
```

<a id="sym-1617365"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/consign.hpp, строка 58 · function

```
bool boost::asio::detail::asio_handler_is_continuation(consign_handler<Handler> * this_handler)
```

Возвращает результат boost_asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–63

```
61 Возвращает boost_asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-1617366"></a>

## boost::asio::async_result::init_wrapper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/consign.hpp, строка 79 · function

```
void boost::asio::async_result::init_wrapper::operator ()(Handler && handler,std::tuple<Values...> values,Args &&...args)
```

AST · строки 79–87

```
82 Вызывает static_cast<Initiation&&>(*this)( detail::consign_handler<decay_t<Handler>, Values...>( static_cast<Handler&&>(handler), static_cast<std::tuple<Values...>&&>(values)), static_cast<Args&&>(args)...)
```

<a id="sym-1617367"></a>

## boost::asio::async_result::init_wrapper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/consign.hpp, строка 90 · function

```
void boost::asio::async_result::init_wrapper::operator ()(Handler && handler,std::tuple<Values...> values,Args &&...args) const
```

AST · строки 90–98

```
93 Вызывает static_cast<const Initiation&>(*this)( detail::consign_handler<decay_t<Handler>, Values...>( static_cast<Handler&&>(handler), static_cast<std::tuple<Values...>&&>(values)), static_cast<Args&&>(args)...)
```

<a id="sym-1617368"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/consign.hpp, строка 102 · function

```
decltype(async_initiate<CompletionToken,Signatures...> (init_wrapper<decay_t<Initiation>> (static_cast<Initiation &&> (initiation)),token.token_,static_cast<std::tuple<Values...> &&> (token.values_),static_cast<Args &&> (args)...)) boost::asio::async_result::initiate(Initiation && initiation,RawCompletionToken && token,Args &&...args)
```

AST · строки 102–116

```
111 Возвращает async_initiate<CompletionToken, Signatures...>( init_wrapper<decay_t<Initiation>>( static_cast<Initiation&&>(initiation)), token.token_, static_cast<std::tuple<Values...>&&>(token.values_), static_cast<Args&&>(args)...)
```

<a id="sym-1617369"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/consign.hpp, строка 125 · function

```
Associator<Handler,DefaultCandidate>::type boost::asio::associator::get(const detail::consign_handler<Handler,Values...> & h)
```

AST · строки 125–129

```
128 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1617370"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/consign.hpp, строка 131 · function

```
auto boost::asio::associator::get(const detail::consign_handler<Handler,Values...> & h,const DefaultCandidate & c)
```

AST · строки 131–136

```
135 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1617371"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/deferred.hpp, строка 31 · function

```
deferred_async_operation<Signature,Initiation,InitArgs...> boost::asio::async_result::initiate(Initiation && initiation,deferred_t,InitArgs &&...args)
```

AST · строки 31–37

```
33 Возвращает deferred_async_operation<Signature, Initiation, InitArgs...>( deferred_init_tag{}, static_cast<Initiation&&>(initiation), static_cast<InitArgs&&>(args)...)
```

<a id="sym-1617372"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/deferred.hpp, строка 47 · function

```
deferred_async_operation<deferred_signatures<Signatures...>,Initiation,InitArgs...> boost::asio::async_result::initiate(Initiation && initiation,deferred_t,InitArgs &&...args)
```

AST · строки 47–54

```
49 Возвращает deferred_async_operation< deferred_signatures<Signatures...>, Initiation, InitArgs...>( deferred_init_tag{}, static_cast<Initiation&&>(initiation), static_cast<InitArgs&&>(args)...)
```

<a id="sym-1617373"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/deferred.hpp, строка 62 · function

```
decltype(deferred_sequence<deferred_async_operation<Signature,Initiation,InitArgs...>,Function> (deferred_init_tag{},deferred_async_operation<Signature,Initiation,InitArgs...> (deferred_init_tag{},static_cast<Initiation &&> (initiation),static_cast<InitArgs &&> (init_args)...),static_cast<Function &&> (token.function_))) boost::asio::async_result::initiate(Initiation && initiation,deferred_function<Function> token,InitArgs &&...init_args)
```

AST · строки 62–86

```
76 Возвращает deferred_sequence< deferred_async_operation< Signature, Initiation, InitArgs...>, Function>(deferred_init_tag{}, deferred_async_operation< Signature, Initiation, InitArgs...>( deferred_init_tag{}, static_cast<Initiation&&>(initiation), static_cast<InitArgs&&>(init_args)...), static_cast<Function&&>(token.function_))
```

<a id="sym-1617374"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/deferred.hpp, строка 94 · function

```
decltype(deferred_sequence<deferred_async_operation<deferred_signatures<Signatures...>,Initiation,InitArgs...>,Function> (deferred_init_tag{},deferred_async_operation<deferred_signatures<Signatures...>,Initiation,InitArgs...> (deferred_init_tag{},static_cast<Initiation &&> (initiation),static_cast<InitArgs &&> (init_args)...),static_cast<Function &&> (token.function_))) boost::asio::async_result::initiate(Initiation && initiation,deferred_function<Function> token,InitArgs &&...init_args)
```

AST · строки 94–118

```
108 Возвращает deferred_sequence< deferred_async_operation< deferred_signatures<Signatures...>, Initiation, InitArgs...>, Function>(deferred_init_tag{}, deferred_async_operation< deferred_signatures<Signatures...>, Initiation, InitArgs...>( deferred_init_tag{}, static_cast<Initiation&&>(initiation), static_cast<InitArgs&&>(init_args)...), static_cast<Function&&>(token.function_))
```

<a id="sym-1617375"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/deferred.hpp, строка 128 · function

```
Associator<Handler,DefaultCandidate>::type boost::asio::associator::get(const detail::deferred_sequence_handler<Handler,Tail> & h)
```

AST · строки 128–132

```
131 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1617376"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/deferred.hpp, строка 134 · function

```
auto boost::asio::associator::get(const detail::deferred_sequence_handler<Handler,Tail> & h,const DefaultCandidate & c)
```

AST · строки 134–139

```
138 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1617377"></a>

## boost::asio::detail::detached_handler::detached_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/detached.hpp, строка 33 · function

```
boost::asio::detail::detached_handler::detached_handler(detached_t)
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-1617378"></a>

## boost::asio::detail::detached_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/detached.hpp, строка 38 · function

```
void boost::asio::detail::detached_handler::operator ()(Args...)
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-1617379"></a>

## boost::asio::async_result::async_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/detached.hpp, строка 54 · function

```
boost::asio::async_result::async_result(completion_handler_type &)
```

AST · строки 54–56

```
55 Пустое тело функции.
```

<a id="sym-1617380"></a>

## boost::asio::async_result::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/detached.hpp, строка 58 · function

```
void boost::asio::async_result::get()
```

AST · строки 58–60

```
59 Пустое тело функции.
```

<a id="sym-1617381"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/detached.hpp, строка 63 · function

```
return_type boost::asio::async_result::initiate(Initiation && initiation,RawCompletionToken &&,Args &&...args)
```

AST · строки 63–69

```
66 Вызывает static_cast<Initiation&&>(initiation)( detail::detached_handler(detached_t()), static_cast<Args&&>(args)...)
```

<a id="sym-1617382"></a>

## boost::asio::error::detail::netdb_category::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/error.ipp, строка 35 · function

```
const char * boost::asio::error::detail::netdb_category::name() const
```

AST · строки 35–38

```
37 Возвращает "asio.netdb"
```

<a id="sym-1617383"></a>

## boost::asio::error::detail::netdb_category::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/error.ipp, строка 40 · function

```
std::string boost::asio::error::detail::netdb_category::message(int value) const
```

AST · строки 40–51

```
42 Если (value == error::host_not_found)
43   Возвращает "Host not found (authoritative)"
44 Если (value == error::host_not_found_try_again)
45   Возвращает "Host not found (non-authoritative), try again later"
46 Если (value == error::no_data)
47   Возвращает "The query is valid, but it does not have associated data"
48 Если (value == error::no_recovery)
49   Возвращает "A non-recoverable error occurred during database lookup"
50 Возвращает "asio.netdb error"
```

<a id="sym-1617384"></a>

## boost::asio::error::get_netdb_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/error.ipp, строка 56 · function

```
const boost::system::error_category & boost::asio::error::get_netdb_category()
```

Границы Ctags · строки 56–60

```
58 Объявляет — static detail::netdb_category instance;
59 Возвращает instance
```

<a id="sym-1617385"></a>

## boost::asio::error::detail::addrinfo_category::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/error.ipp, строка 67 · function

```
const char * boost::asio::error::detail::addrinfo_category::name() const
```

AST · строки 67–70

```
69 Возвращает "asio.addrinfo"
```

<a id="sym-1617386"></a>

## boost::asio::error::detail::addrinfo_category::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/error.ipp, строка 72 · function

```
std::string boost::asio::error::detail::addrinfo_category::message(int value) const
```

AST · строки 72–79

```
74 Если (value == error::service_not_found)
75   Возвращает "Service not found"
76 Если (value == error::socket_type_not_supported)
77   Возвращает "Socket type not supported"
78 Возвращает "asio.addrinfo error"
```

<a id="sym-1617387"></a>

## boost::asio::error::get_addrinfo_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/error.ipp, строка 84 · function

```
const boost::system::error_category & boost::asio::error::get_addrinfo_category()
```

Границы Ctags · строки 84–88

```
86 Объявляет — static detail::addrinfo_category instance;
87 Возвращает instance
```

<a id="sym-1617388"></a>

## boost::asio::error::detail::misc_category::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/error.ipp, строка 97 · function

```
const char * boost::asio::error::detail::misc_category::name() const
```

AST · строки 97–100

```
99 Возвращает "asio.misc"
```

<a id="sym-1617389"></a>

## boost::asio::error::detail::misc_category::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/error.ipp, строка 102 · function

```
std::string boost::asio::error::detail::misc_category::message(int value) const
```

AST · строки 102–113

```
104 Если (value == error::already_open)
105   Возвращает "Already open"
106 Если (value == error::eof)
107   Возвращает "End of file"
108 Если (value == error::not_found)
109   Возвращает "Element not found"
110 Если (value == error::fd_set_failure)
111   Возвращает "The descriptor does not fit into the select call's fd_set"
112 Возвращает "asio.misc error"
```

<a id="sym-1617390"></a>

## boost::asio::error::get_misc_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/error.ipp, строка 118 · function

```
const boost::system::error_category & boost::asio::error::get_misc_category()
```

Границы Ctags · строки 118–122

```
120 Объявляет — static detail::misc_category instance;
121 Возвращает instance
```

<a id="sym-1617391"></a>

## boost::asio::use_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/execution_context.hpp, строка 30 · function

```
Service & boost::asio::use_service(execution_context & e)
```

Границы Ctags · строки 30–36

```
33 Операция — (void)static_cast<execution_context::service*>(static_cast<Service*>(0))
35 Возвращает e.service_registry_->template use_service<Service>()
```

<a id="sym-1617392"></a>

## boost::asio::make_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/execution_context.hpp, строка 39 · function

```
Service & boost::asio::make_service(execution_context & e,Args &&...args)
```

Границы Ctags · строки 39–47

```
41 Объявляет — detail::scoped_ptr<Service> svc( new Service(e, static_cast<Args&&>(args)...));
43 Вызывает e.service_registry_->template add_service<Service>(svc.get())
44 Объявляет — Service& result = *svc;
45 Вызывает svc.release()
46 Возвращает result
```

<a id="sym-1617393"></a>

## boost::asio::add_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/execution_context.hpp, строка 50 · function

```
void boost::asio::add_service(execution_context & e,Service * svc)
```

AST · строки 50–56

```
53 Операция — (void)static_cast<execution_context::service*>(static_cast<Service*>(0))
55 Вызывает e.service_registry_->template add_service<Service>(svc)
```

<a id="sym-1617394"></a>

## boost::asio::has_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/execution_context.hpp, строка 59 · function

```
bool boost::asio::has_service(execution_context & e)
```

AST · строки 59–65

```
62 Операция — (void)static_cast<execution_context::service*>(static_cast<Service*>(0))
64 Возвращает e.service_registry_->template has_service<Service>()
```

<a id="sym-1617395"></a>

## boost::asio::execution_context::service::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/execution_context.hpp, строка 69 · function

```
execution_context & boost::asio::execution_context::service::context()
```

Границы Ctags · строки 69–72

```
71 Возвращает owner_
```

<a id="sym-1617396"></a>

## boost::asio::execution_context::execution_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/execution_context.ipp, строка 27 · function

```
boost::asio::execution_context::execution_context()
```

AST · строки 27–30

```
28 Инициализирует — : service_registry_(new boost::asio::detail::service_registry(*this))
29 Пустое тело функции.
```

<a id="sym-1617397"></a>

## boost::asio::execution_context::execution_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/execution_context.ipp, строка 32 · function

```
boost::asio::execution_context::execution_context(const execution_context::service_maker & initial_services)
```

AST · строки 32–37

```
34 Инициализирует — : service_registry_(new boost::asio::detail::service_registry(*this))
36 Вызывает initial_services.make(*this)
```

<a id="sym-1617398"></a>

## boost::asio::execution_context::~execution_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/execution_context.ipp, строка 39 · function

```
boost::asio::execution_context::~execution_context()
```

AST · строки 39–44

```
41 Вызывает shutdown()
42 Вызывает destroy()
43 Операция — delete service_registry_
```

<a id="sym-1617399"></a>

## boost::asio::execution_context::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/execution_context.ipp, строка 46 · function

```
void boost::asio::execution_context::shutdown()
```

Передаёт управление service_registry_->shutdown_services без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает service_registry_->shutdown_services()
```

<a id="sym-1617400"></a>

## boost::asio::execution_context::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/execution_context.ipp, строка 51 · function

```
void boost::asio::execution_context::destroy()
```

Передаёт управление service_registry_->destroy_services без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает service_registry_->destroy_services()
```

<a id="sym-1617401"></a>

## boost::asio::execution_context::notify_fork

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/execution_context.ipp, строка 56 · function

```
void boost::asio::execution_context::notify_fork(boost::asio::execution_context::fork_event event)
```

Передаёт управление service_registry_->notify_fork с аргументами event. Сам вызов записан как отдельная инструкция.

AST · строки 56–60

```
59 Вызывает service_registry_->notify_fork(event)
```

<a id="sym-1617402"></a>

## boost::asio::execution_context::service::service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/execution_context.ipp, строка 62 · function

```
boost::asio::execution_context::service::service(execution_context & owner)
```

Границы Ctags · строки 62–66

```
65 Пустое тело функции.
```

<a id="sym-1617403"></a>

## boost::asio::execution_context::service::~service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/execution_context.ipp, строка 68 · function

```
boost::asio::execution_context::service::~service()
```

Границы Ctags · строки 68–70

```
69 Пустое тело функции.
```

<a id="sym-1617404"></a>

## boost::asio::execution_context::service::notify_fork

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/execution_context.ipp, строка 72 · function

```
void boost::asio::execution_context::service::notify_fork(execution_context::fork_event)
```

Границы Ctags · строки 72–74

```
73 Пустое тело функции.
```

<a id="sym-1617405"></a>

## boost::asio::execution_context::service_maker::~service_maker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/execution_context.ipp, строка 76 · function

```
boost::asio::execution_context::service_maker::~service_maker()
```

Границы Ctags · строки 76–78

```
77 Пустое тело функции.
```

<a id="sym-1617406"></a>

## boost::asio::service_already_exists::service_already_exists

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/execution_context.ipp, строка 80 · function

```
boost::asio::service_already_exists::service_already_exists()
```

AST · строки 80–83

```
81 Инициализирует — : std::logic_error("Service already exists.")
82 Пустое тело функции.
```

<a id="sym-1617407"></a>

## boost::asio::invalid_service_owner::invalid_service_owner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/execution_context.ipp, строка 85 · function

```
boost::asio::invalid_service_owner::invalid_service_owner()
```

AST · строки 85–88

```
86 Инициализирует — : std::logic_error("Invalid service owner.")
87 Пустое тело функции.
```

<a id="sym-1617408"></a>

## boost::asio::executor::impl::create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 44 · function

```
impl_base * boost::asio::executor::impl::create(const Executor & e,Allocator a=Allocator ())
```

AST · строки 44–50

```
46 Объявляет — raw_mem mem(a);
47 Объявляет — impl* p = new (mem.ptr_) impl(e, a);
48 Записывает в mem.ptr_ значение 0
49 Возвращает p
```

<a id="sym-1617409"></a>

## boost::asio::executor::impl::create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 52 · function

```
impl_base * boost::asio::executor::impl::create(std::nothrow_t,const Executor & e)
```

AST · строки 52–55

```
54 Возвращает new (std::nothrow) impl(e, std::allocator<void>())
```

<a id="sym-1617410"></a>

## boost::asio::executor::impl::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 57 · function

```
boost::asio::executor::impl::impl(const Executor & e,const Allocator & a)
```

AST · строки 57–63

```
58 Инициализирует — : impl_base(false), ref_count_(1), executor_(e), allocator_(a)
62 Пустое тело функции.
```

<a id="sym-1617411"></a>

## boost::asio::executor::impl::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 65 · function

```
impl_base * boost::asio::executor::impl::clone() const
```

AST · строки 65–69

```
67 Вызывает detail::ref_count_up(ref_count_)
68 Возвращает const_cast<impl_base*>(static_cast<const impl_base*>(this))
```

<a id="sym-1617412"></a>

## boost::asio::executor::impl::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 71 · function

```
void boost::asio::executor::impl::destroy()
```

AST · строки 71–80

```
73 Если (detail::ref_count_down(ref_count_))
75   Объявляет — allocator_type alloc(allocator_);
76   Объявляет — impl* p = this;
77   Вызывает p->~impl()
78   Вызывает alloc.deallocate(p, 1)
```

<a id="sym-1617413"></a>

## boost::asio::executor::impl::on_work_started

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 82 · function

```
void boost::asio::executor::impl::on_work_started()
```

Передаёт управление executor_.on_work_started без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает executor_.on_work_started()
```

<a id="sym-1617414"></a>

## boost::asio::executor::impl::on_work_finished

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 87 · function

```
void boost::asio::executor::impl::on_work_finished()
```

Передаёт управление executor_.on_work_finished без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает executor_.on_work_finished()
```

<a id="sym-1617415"></a>

## boost::asio::executor::impl::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 92 · function

```
execution_context & boost::asio::executor::impl::context()
```

Возвращает результат executor_.context без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 92–95

```
94 Возвращает executor_.context()
```

<a id="sym-1617416"></a>

## boost::asio::executor::impl::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 97 · function

```
void boost::asio::executor::impl::dispatch(function && f)
```

AST · строки 97–100

```
99 Вызывает executor_.dispatch(static_cast<function&&>(f), allocator_)
```

<a id="sym-1617417"></a>

## boost::asio::executor::impl::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 102 · function

```
void boost::asio::executor::impl::post(function && f)
```

AST · строки 102–105

```
104 Вызывает executor_.post(static_cast<function&&>(f), allocator_)
```

<a id="sym-1617418"></a>

## boost::asio::executor::impl::defer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 107 · function

```
void boost::asio::executor::impl::defer(function && f)
```

AST · строки 107–110

```
109 Вызывает executor_.defer(static_cast<function&&>(f), allocator_)
```

<a id="sym-1617419"></a>

## boost::asio::executor::impl::target_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 112 · function

```
type_id_result_type boost::asio::executor::impl::target_type() const
```

AST · строки 112–115

```
114 Возвращает type_id<Executor>()
```

<a id="sym-1617420"></a>

## boost::asio::executor::impl::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 117 · function

```
void * boost::asio::executor::impl::target()
```

Применяет унарный оператор & к executor_ и возвращает результат.

AST · строки 117–120

```
119 Возвращает &executor_
```

<a id="sym-1617421"></a>

## boost::asio::executor::impl::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 122 · function

```
const void * boost::asio::executor::impl::target() const
```

Применяет унарный оператор & к executor_ и возвращает результат.

AST · строки 122–125

```
124 Возвращает &executor_
```

<a id="sym-1617422"></a>

## boost::asio::executor::impl::equals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 127 · function

```
bool boost::asio::executor::impl::equals(const impl_base * e) const
```

AST · строки 127–134

```
129 Если (this == e)
130   Возвращает true
131 Если (target_type() != e->target_type())
132   Возвращает false
133 Возвращает executor_ == *static_cast<const Executor*>(e->target())
```

<a id="sym-1617423"></a>

## boost::asio::executor::impl::raw_mem::raw_mem

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 146 · function

```
boost::asio::executor::impl::raw_mem::raw_mem(const Allocator & a)
```

AST · строки 146–150

```
147 Инициализирует — : allocator_(a), ptr_(allocator_.allocate(1))
149 Пустое тело функции.
```

<a id="sym-1617424"></a>

## boost::asio::executor::impl::raw_mem::~raw_mem

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 152 · function

```
boost::asio::executor::impl::raw_mem::~raw_mem()
```

AST · строки 152–156

```
154 Если (ptr_)
155   Вызывает allocator_.deallocate(ptr_, 1)
```

<a id="sym-1617425"></a>

## boost::asio::executor::impl::raw_mem::raw_mem

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 160 · prototype

```
boost::asio::executor::impl::raw_mem::raw_mem(const raw_mem &)
```

Комментарий исходника

```
Disallow copying and assignment.
```

<a id="sym-1617426"></a>

## boost::asio::executor::impl::raw_mem::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 161 · prototype

```
raw_mem boost::asio::executor::impl::raw_mem::operator =(const raw_mem &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1617427"></a>

## boost::asio::executor::impl::create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 171 · function

```
impl_base * boost::asio::executor::impl::create(const system_executor &,const Allocator &=Allocator ())
```

AST · строки 171–175

```
174 Возвращает &detail::global<impl<system_executor, std::allocator<void>> >()
```

<a id="sym-1617428"></a>

## boost::asio::executor::impl::create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 177 · function

```
impl_base * boost::asio::executor::impl::create(std::nothrow_t,const system_executor &)
```

AST · строки 177–180

```
179 Возвращает &detail::global<impl<system_executor, std::allocator<void>> >()
```

<a id="sym-1617429"></a>

## boost::asio::executor::impl::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 182 · function

```
boost::asio::executor::impl::impl()
```

AST · строки 182–185

```
183 Инициализирует — : impl_base(true)
184 Пустое тело функции.
```

<a id="sym-1617430"></a>

## boost::asio::executor::impl::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 187 · function

```
impl_base * boost::asio::executor::impl::clone() const
```

AST · строки 187–190

```
189 Возвращает const_cast<impl_base*>(static_cast<const impl_base*>(this))
```

<a id="sym-1617431"></a>

## boost::asio::executor::impl::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 192 · function

```
void boost::asio::executor::impl::destroy()
```

AST · строки 192–194

```
193 Пустое тело функции.
```

<a id="sym-1617432"></a>

## boost::asio::executor::impl::on_work_started

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 196 · function

```
void boost::asio::executor::impl::on_work_started()
```

Передаёт управление executor_.on_work_started без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 196–199

```
198 Вызывает executor_.on_work_started()
```

<a id="sym-1617433"></a>

## boost::asio::executor::impl::on_work_finished

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 201 · function

```
void boost::asio::executor::impl::on_work_finished()
```

Передаёт управление executor_.on_work_finished без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 201–204

```
203 Вызывает executor_.on_work_finished()
```

<a id="sym-1617434"></a>

## boost::asio::executor::impl::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 206 · function

```
execution_context & boost::asio::executor::impl::context()
```

Возвращает результат executor_.context без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 206–209

```
208 Возвращает executor_.context()
```

<a id="sym-1617435"></a>

## boost::asio::executor::impl::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 211 · function

```
void boost::asio::executor::impl::dispatch(function && f)
```

AST · строки 211–215

```
213 Вызывает executor_.dispatch(static_cast<function&&>(f), std::allocator<void>())
```

<a id="sym-1617436"></a>

## boost::asio::executor::impl::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 217 · function

```
void boost::asio::executor::impl::post(function && f)
```

AST · строки 217–221

```
219 Вызывает executor_.post(static_cast<function&&>(f), std::allocator<void>())
```

<a id="sym-1617437"></a>

## boost::asio::executor::impl::defer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 223 · function

```
void boost::asio::executor::impl::defer(function && f)
```

AST · строки 223–227

```
225 Вызывает executor_.defer(static_cast<function&&>(f), std::allocator<void>())
```

<a id="sym-1617438"></a>

## boost::asio::executor::impl::target_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 229 · function

```
type_id_result_type boost::asio::executor::impl::target_type() const
```

AST · строки 229–232

```
231 Возвращает type_id<system_executor>()
```

<a id="sym-1617439"></a>

## boost::asio::executor::impl::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 234 · function

```
void * boost::asio::executor::impl::target()
```

Применяет унарный оператор & к executor_ и возвращает результат.

AST · строки 234–237

```
236 Возвращает &executor_
```

<a id="sym-1617440"></a>

## boost::asio::executor::impl::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 239 · function

```
const void * boost::asio::executor::impl::target() const
```

Применяет унарный оператор & к executor_ и возвращает результат.

AST · строки 239–242

```
241 Возвращает &executor_
```

<a id="sym-1617441"></a>

## boost::asio::executor::impl::equals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 244 · function

```
bool boost::asio::executor::impl::equals(const impl_base * e) const
```

Результат определяет оператор == для левого операнда this и правого операнда e.

AST · строки 244–247

```
246 Возвращает this == e
```

<a id="sym-1617442"></a>

## boost::asio::executor::executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 254 · function

```
boost::asio::executor::executor(Executor e)
```

AST · строки 254–257

```
255 Инициализирует — : impl_(impl<Executor, std::allocator<void>>::create(e))
256 Пустое тело функции.
```

<a id="sym-1617443"></a>

## boost::asio::executor::executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 260 · function

```
boost::asio::executor::executor(std::nothrow_t,Executor e)
```

AST · строки 260–263

```
261 Инициализирует — : impl_(impl<Executor, std::allocator<void>>::create(std::nothrow, e))
262 Пустое тело функции.
```

<a id="sym-1617444"></a>

## boost::asio::executor::executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 266 · function

```
boost::asio::executor::executor(allocator_arg_t,const Allocator & a,Executor e)
```

AST · строки 266–269

```
267 Инициализирует — : impl_(impl<Executor, Allocator>::create(e, a))
268 Пустое тело функции.
```

<a id="sym-1617445"></a>

## boost::asio::executor::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 272 · function

```
void boost::asio::executor::dispatch(Function && f,const Allocator & a) const
```

AST · строки 272–280

```
275 Объявляет — impl_base* i = get_impl();
276 Если (i->fast_dispatch_)
277   Вызывает system_executor().dispatch(static_cast<Function&&>(f), a)
278 Иначе
279   Вызывает i->dispatch(function(static_cast<Function&&>(f), a))
```

<a id="sym-1617446"></a>

## boost::asio::executor::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 283 · function

```
void boost::asio::executor::post(Function && f,const Allocator & a) const
```

AST · строки 283–287

```
286 Вызывает get_impl()->post(function(static_cast<Function&&>(f), a))
```

<a id="sym-1617447"></a>

## boost::asio::executor::defer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 290 · function

```
void boost::asio::executor::defer(Function && f,const Allocator & a) const
```

AST · строки 290–294

```
293 Вызывает get_impl()->defer(function(static_cast<Function&&>(f), a))
```

<a id="sym-1617448"></a>

## boost::asio::executor::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 297 · function

```
Executor * boost::asio::executor::target()
```

AST · строки 297–301

```
299 Возвращает impl_ && impl_->target_type() == type_id<Executor>() ? static_cast<Executor*>(impl_->target()) : 0
```

<a id="sym-1617449"></a>

## boost::asio::executor::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.hpp, строка 304 · function

```
const Executor * boost::asio::executor::target() const
```

AST · строки 304–308

```
306 Возвращает impl_ && impl_->target_type() == type_id<Executor>() ? static_cast<Executor*>(impl_->target()) : 0
```

<a id="sym-1617450"></a>

## boost::asio::bad_executor::bad_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.ipp, строка 29 · function

```
boost::asio::bad_executor::bad_executor()
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-1617451"></a>

## boost::asio::bad_executor::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/executor.ipp, строка 33 · function

```
const char * boost::asio::bad_executor::what() const
```

AST · строки 33–36

```
35 Возвращает "bad executor"
```

<a id="sym-1617452"></a>

## boost::asio::use_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/io_context.hpp, строка 35 · function

```
Service & boost::asio::use_service(io_context & ioc)
```

Границы Ctags · строки 35–42

```
38 Операция — (void)static_cast<execution_context::service*>(static_cast<Service*>(0))
39 Операция — (void)static_cast<const execution_context::id*>(&Service::id)
41 Возвращает ioc.service_registry_->template use_service<Service>(ioc)
```

<a id="sym-1617453"></a>

## boost::asio::use_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/io_context.hpp, строка 45 · function

```
detail::io_context_impl & boost::asio::use_service(io_context & ioc)
```

Границы Ctags · строки 45–49

```
48 Возвращает ioc.impl_
```

<a id="sym-1617454"></a>

## boost::asio::io_context::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/io_context.hpp, строка 54 · function

```
io_context::executor_type boost::asio::io_context::get_executor()
```

Возвращает результат executor_type с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает executor_type(*this)
```

<a id="sym-1617455"></a>

## boost::asio::io_context::run_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/io_context.hpp, строка 60 · function

```
std::size_t boost::asio::io_context::run_for(const chrono::duration<Rep,Period> & rel_time)
```

AST · строки 60–64

```
63 Возвращает this->run_until(chrono::steady_clock::now() + rel_time)
```

<a id="sym-1617456"></a>

## boost::asio::io_context::run_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/io_context.hpp, строка 67 · function

```
std::size_t boost::asio::io_context::run_until(const chrono::time_point<Clock,Duration> & abs_time)
```

AST · строки 67–75

```
70 Объявляет — std::size_t n = 0;
71 Цикл с условием — while (this->run_one_until(abs_time))
72   Если (n != (std::numeric_limits<std::size_t>::max)())
73     Операция — ++n
74 Возвращает n
```

<a id="sym-1617457"></a>

## boost::asio::io_context::run_one_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/io_context.hpp, строка 78 · function

```
std::size_t boost::asio::io_context::run_one_for(const chrono::duration<Rep,Period> & rel_time)
```

AST · строки 78–82

```
81 Возвращает this->run_one_until(chrono::steady_clock::now() + rel_time)
```

<a id="sym-1617458"></a>

## boost::asio::io_context::run_one_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/io_context.hpp, строка 85 · function

```
std::size_t boost::asio::io_context::run_one_until(const chrono::time_point<Clock,Duration> & abs_time)
```

AST · строки 85–108

```
88 Объявляет — typename Clock::time_point now = Clock::now();
89 Цикл с условием — while (now < abs_time)
91   Объявляет — typename Clock::duration rel_time = abs_time - now;
92   Если (rel_time > chrono::seconds(1))
93     Записывает в rel_time значение chrono::seconds(1)
95   Объявляет — boost::system::error_code ec;
96   Объявляет — std::size_t s = impl_.wait_one( static_cast<long>(chrono::duration_cast< chrono::microseconds>(rel_time).count()), ec);
99   Вызывает boost::asio::detail::throw_error(ec)
101   Если (s || impl_.stopped())
102     Возвращает s
104   Записывает в now значение Clock::now()
107 Возвращает 0
```

<a id="sym-1617459"></a>

## boost::asio::io_context::wrap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/io_context.hpp, строка 118 · function

```
unspecified boost::asio::io_context::wrap(Handler handler)
```

AST · строки 118–121

```
120 Возвращает detail::wrapped_handler<io_context&, Handler>(*this, handler)
```

<a id="sym-1617460"></a>

## boost::asio::io_context::basic_executor_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/io_context.hpp, строка 127 · function

```
io_context::basic_executor_type<Allocator,Bits> & boost::asio::io_context::basic_executor_type::operator =(const basic_executor_type & other)
```

Границы Ctags · строки 127–144

```
130 Если (this != &other)
132   Записывает в static_cast<Allocator&>(*this) значение static_cast<const Allocator&>(other)
133   Объявляет — io_context* old_io_context = context_ptr();
134   Записывает в target_ значение other.target_
135   Если (Bits & outstanding_work_tracked)
137     Если (context_ptr())
138       Вызывает context_ptr()->impl_.work_started()
139     Если (old_io_context)
140       Вызывает old_io_context->impl_.work_finished()
143 Возвращает *this
```

<a id="sym-1617461"></a>

## boost::asio::io_context::basic_executor_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/io_context.hpp, строка 148 · function

```
io_context::basic_executor_type<Allocator,Bits> & boost::asio::io_context::basic_executor_type::operator =(basic_executor_type && other)
```

Границы Ctags · строки 148–164

```
151 Если (this != &other)
153   Записывает в static_cast<Allocator&>(*this) значение static_cast<Allocator&&>(other)
154   Объявляет — io_context* old_io_context = context_ptr();
155   Записывает в target_ значение other.target_
156   Если (Bits & outstanding_work_tracked)
158     Записывает в other.target_ значение 0
159     Если (old_io_context)
160       Вызывает old_io_context->impl_.work_finished()
163 Возвращает *this
```

<a id="sym-1617462"></a>

## boost::asio::io_context::basic_executor_type::running_in_this_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/io_context.hpp, строка 168 · function

```
bool boost::asio::io_context::basic_executor_type::running_in_this_thread() const
```

Границы Ctags · строки 168–171

```
170 Возвращает context_ptr()->impl_.can_dispatch()
```

<a id="sym-1617463"></a>

## boost::asio::io_context::basic_executor_type::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/io_context.hpp, строка 175 · function

```
void boost::asio::io_context::basic_executor_type::execute(Function && f) const
```

Границы Ctags с фрагментами · строки 175–218

```
178 Операция — typedef decay_t<Function> function_type;
182 Если ((bits() & blocking_never) == 0 && context_ptr()->impl_.can_dispatch())
185   Объявляет — function_type tmp(static_cast<Function&&>(f));
187   Ветка препроцессора — #if !defined(BOOST_ASIO_NO_EXCEPTIONS)
188     Защищённый блок — try
190       Операция — #endif // !defined(BOOST_ASIO_NO_EXCEPTIONS)
191       Объявляет — detail::fenced_block b(detail::fenced_block::full);
192       Вызывает static_cast<function_type&&>(tmp)()
193       Завершает вызов без значения
194       Ветка препроцессора — #if !defined(BOOST_ASIO_NO_EXCEPTIONS)
196       Обработчик исключения — catch (...)
198         Вызывает context_ptr()->impl_.capture_current_exception()
199         Завершает вызов без значения
205 Операция — typedef detail::executor_op<function_type, Allocator, detail::operation> op;
206 Объявляет — typename op::ptr p = { detail::addressof(static_cast<const Allocator&>(*this)), op::ptr::allocate(static_cast<const Allocator&>(*this)), 0 };
209 Записывает в p.p значение new (p.v) op(static_cast<Function&&>(f), static_cast<const Allocator&>(*this))
212 Вызывает BOOST_ASIO_HANDLER_CREATION((*context_ptr(), *p.p, "io_context", context_ptr(), 0, "execute"))
215 Вызывает context_ptr()->impl_.post_immediate_completion(p.p, (bits() & relationship_continuation) != 0)
217 Записывает в p.v значение p.p = 0
```

<a id="sym-1617464"></a>

## boost::asio::io_context::basic_executor_type::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/io_context.hpp, строка 223 · function

```
io_context & boost::asio::io_context::basic_executor_type::context() const
```

AST · строки 223–226

```
225 Возвращает *context_ptr()
```

<a id="sym-1617465"></a>

## boost::asio::io_context::basic_executor_type::on_work_started

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/io_context.hpp, строка 230 · function

```
void boost::asio::io_context::basic_executor_type::on_work_started() const
```

Границы Ctags · строки 230–233

```
232 Вызывает context_ptr()->impl_.work_started()
```

<a id="sym-1617466"></a>

## boost::asio::io_context::basic_executor_type::on_work_finished

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/io_context.hpp, строка 237 · function

```
void boost::asio::io_context::basic_executor_type::on_work_finished() const
```

Границы Ctags · строки 237–240

```
239 Вызывает context_ptr()->impl_.work_finished()
```

<a id="sym-1617467"></a>

## boost::asio::io_context::basic_executor_type::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/io_context.hpp, строка 244 · function

```
void boost::asio::io_context::basic_executor_type::dispatch(Function && f,const OtherAllocator & a) const
```

Границы Ctags · строки 244–271

```
247 Операция — typedef decay_t<Function> function_type;
250 Если (context_ptr()->impl_.can_dispatch())
253   Объявляет — function_type tmp(static_cast<Function&&>(f));
255   Объявляет — detail::fenced_block b(detail::fenced_block::full);
256   Вызывает static_cast<function_type&&>(tmp)()
257   Завершает вызов без значения
261 Операция — typedef detail::executor_op<function_type, OtherAllocator, detail::operation> op;
263 Объявляет — typename op::ptr p = { detail::addressof(a), op::ptr::allocate(a), 0 };
264 Записывает в p.p значение new (p.v) op(static_cast<Function&&>(f), a)
266 Вызывает BOOST_ASIO_HANDLER_CREATION((*context_ptr(), *p.p, "io_context", context_ptr(), 0, "dispatch"))
269 Вызывает context_ptr()->impl_.post_immediate_completion(p.p, false)
270 Записывает в p.v значение p.p = 0
```

<a id="sym-1617468"></a>

## boost::asio::io_context::basic_executor_type::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/io_context.hpp, строка 275 · function

```
void boost::asio::io_context::basic_executor_type::post(Function && f,const OtherAllocator & a) const
```

Границы Ctags · строки 275–289

```
279 Операция — typedef detail::executor_op<decay_t<Function>, OtherAllocator, detail::operation> op;
281 Объявляет — typename op::ptr p = { detail::addressof(a), op::ptr::allocate(a), 0 };
282 Записывает в p.p значение new (p.v) op(static_cast<Function&&>(f), a)
284 Вызывает BOOST_ASIO_HANDLER_CREATION((*context_ptr(), *p.p, "io_context", context_ptr(), 0, "post"))
287 Вызывает context_ptr()->impl_.post_immediate_completion(p.p, false)
288 Записывает в p.v значение p.p = 0
```

<a id="sym-1617469"></a>

## boost::asio::io_context::basic_executor_type::defer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/io_context.hpp, строка 293 · function

```
void boost::asio::io_context::basic_executor_type::defer(Function && f,const OtherAllocator & a) const
```

Границы Ctags · строки 293–307

```
297 Операция — typedef detail::executor_op<decay_t<Function>, OtherAllocator, detail::operation> op;
299 Объявляет — typename op::ptr p = { detail::addressof(a), op::ptr::allocate(a), 0 };
300 Записывает в p.p значение new (p.v) op(static_cast<Function&&>(f), a)
302 Вызывает BOOST_ASIO_HANDLER_CREATION((*context_ptr(), *p.p, "io_context", context_ptr(), 0, "defer"))
305 Вызывает context_ptr()->impl_.post_immediate_completion(p.p, true)
306 Записывает в p.v значение p.p = 0
```

<a id="sym-1617470"></a>

## boost::asio::io_context::service::get_io_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/io_context.hpp, строка 310 · function

```
boost::asio::io_context & boost::asio::io_context::service::get_io_context()
```

Границы Ctags · строки 310–313

```
312 Возвращает static_cast<boost::asio::io_context&>(context())
```

<a id="sym-1617471"></a>

## boost::asio::io_context::io_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/io_context.ipp, строка 38 · function

```
boost::asio::io_context::io_context()
```

AST · строки 38–42

```
39 Инициализирует — : execution_context(config_from_concurrency_hint()), impl_(add_impl(new impl_type(*this, false)))
41 Пустое тело функции.
```

<a id="sym-1617472"></a>

## boost::asio::io_context::io_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/io_context.ipp, строка 44 · function

```
boost::asio::io_context::io_context(int concurrency_hint)
```

AST · строки 44–48

```
45 Инициализирует — : execution_context(config_from_concurrency_hint(concurrency_hint)), impl_(add_impl(new impl_type(*this, false)))
47 Пустое тело функции.
```

<a id="sym-1617473"></a>

## boost::asio::io_context::io_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/io_context.ipp, строка 50 · function

```
boost::asio::io_context::io_context(const execution_context::service_maker & initial_services)
```

AST · строки 50–54

```
51 Инициализирует — : execution_context(initial_services), impl_(add_impl(new impl_type(*this, false)))
53 Пустое тело функции.
```

<a id="sym-1617474"></a>

## boost::asio::io_context::add_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/io_context.ipp, строка 56 · function

```
io_context::impl_type & boost::asio::io_context::add_impl(io_context::impl_type * impl)
```

Границы Ctags · строки 56–61

```
58 Объявляет — boost::asio::detail::scoped_ptr<impl_type> scoped_impl(impl);
59 Вызывает boost::asio::add_service<impl_type>(*this, scoped_impl.get())
60 Возвращает *scoped_impl.release()
```

<a id="sym-1617475"></a>

## boost::asio::io_context::~io_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/io_context.ipp, строка 63 · function

```
boost::asio::io_context::~io_context()
```

Передаёт управление shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает shutdown()
```

<a id="sym-1617476"></a>

## boost::asio::io_context::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/io_context.ipp, строка 68 · function

```
io_context::count_type boost::asio::io_context::run()
```

AST · строки 68–74

```
70 Объявляет — boost::system::error_code ec;
71 Объявляет — count_type s = impl_.run(ec);
72 Вызывает boost::asio::detail::throw_error(ec)
73 Возвращает s
```

<a id="sym-1617477"></a>

## boost::asio::io_context::run_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/io_context.ipp, строка 76 · function

```
io_context::count_type boost::asio::io_context::run_one()
```

AST · строки 76–82

```
78 Объявляет — boost::system::error_code ec;
79 Объявляет — count_type s = impl_.run_one(ec);
80 Вызывает boost::asio::detail::throw_error(ec)
81 Возвращает s
```

<a id="sym-1617478"></a>

## boost::asio::io_context::poll

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/io_context.ipp, строка 84 · function

```
io_context::count_type boost::asio::io_context::poll()
```

AST · строки 84–90

```
86 Объявляет — boost::system::error_code ec;
87 Объявляет — count_type s = impl_.poll(ec);
88 Вызывает boost::asio::detail::throw_error(ec)
89 Возвращает s
```

<a id="sym-1617479"></a>

## boost::asio::io_context::poll_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/io_context.ipp, строка 92 · function

```
io_context::count_type boost::asio::io_context::poll_one()
```

AST · строки 92–98

```
94 Объявляет — boost::system::error_code ec;
95 Объявляет — count_type s = impl_.poll_one(ec);
96 Вызывает boost::asio::detail::throw_error(ec)
97 Возвращает s
```

<a id="sym-1617480"></a>

## boost::asio::io_context::stop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/io_context.ipp, строка 100 · function

```
void boost::asio::io_context::stop()
```

Передаёт управление impl_.stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает impl_.stop()
```

<a id="sym-1617481"></a>

## boost::asio::io_context::stopped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/io_context.ipp, строка 105 · function

```
bool boost::asio::io_context::stopped() const
```

Возвращает результат impl_.stopped без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает impl_.stopped()
```

<a id="sym-1617482"></a>

## boost::asio::io_context::restart

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/io_context.ipp, строка 110 · function

```
void boost::asio::io_context::restart()
```

Передаёт управление impl_.restart без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает impl_.restart()
```

<a id="sym-1617483"></a>

## boost::asio::io_context::service::service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/io_context.ipp, строка 115 · function

```
boost::asio::io_context::service::service(boost::asio::io_context & owner)
```

Границы Ctags · строки 115–118

```
117 Пустое тело функции.
```

<a id="sym-1617484"></a>

## boost::asio::io_context::service::~service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/io_context.ipp, строка 120 · function

```
boost::asio::io_context::service::~service()
```

Границы Ctags · строки 120–122

```
121 Пустое тело функции.
```

<a id="sym-1617485"></a>

## boost::asio::io_context::service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/io_context.ipp, строка 124 · function

```
void boost::asio::io_context::service::shutdown()
```

Границы Ctags · строки 124–126

```
125 Пустое тело функции.
```

<a id="sym-1617486"></a>

## boost::asio::io_context::service::notify_fork

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/io_context.ipp, строка 128 · function

```
void boost::asio::io_context::service::notify_fork(io_context::fork_event)
```

Границы Ctags · строки 128–130

```
129 Пустое тело функции.
```

<a id="sym-1617487"></a>

## boost::asio::multiple_exceptions::multiple_exceptions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/multiple_exceptions.ipp, строка 26 · function

```
boost::asio::multiple_exceptions::multiple_exceptions(std::exception_ptr first)
```

AST · строки 26–30

```
28 Инициализирует — : first_(static_cast<std::exception_ptr&&>(first))
29 Пустое тело функции.
```

<a id="sym-1617488"></a>

## boost::asio::multiple_exceptions::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/multiple_exceptions.ipp, строка 32 · function

```
const char * boost::asio::multiple_exceptions::what() const
```

AST · строки 32–35

```
34 Возвращает "multiple exceptions"
```

<a id="sym-1617489"></a>

## boost::asio::multiple_exceptions::first_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/multiple_exceptions.ipp, строка 37 · function

```
std::exception_ptr boost::asio::multiple_exceptions::first_exception() const
```

AST · строки 37–40

```
39 Возвращает first_
```

<a id="sym-1617490"></a>

## boost::asio::detail::prepend_handler::prepend_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/prepend.hpp, строка 40 · function

```
boost::asio::detail::prepend_handler::prepend_handler(H && handler,std::tuple<Values...> values)
```

AST · строки 40–44

```
41 Инициализирует — : handler_(static_cast<H&&>(handler)), values_(static_cast<std::tuple<Values...>&&>(values))
43 Пустое тело функции.
```

<a id="sym-1617491"></a>

## boost::asio::detail::prepend_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/prepend.hpp, строка 47 · function

```
void boost::asio::detail::prepend_handler::operator ()(Args &&...args)
```

AST · строки 47–52

```
49 Вызывает this->invoke( index_sequence_for<Values...>{}, static_cast<Args&&>(args)...)
```

<a id="sym-1617492"></a>

## boost::asio::detail::prepend_handler::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/prepend.hpp, строка 55 · function

```
void boost::asio::detail::prepend_handler::invoke(index_sequence<I...>,Args &&...args)
```

AST · строки 55–60

```
57 Вызывает static_cast<Handler&&>(handler_)( static_cast<Values&&>(std::get<I>(values_))..., static_cast<Args&&>(args)...)
```

<a id="sym-1617493"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/prepend.hpp, строка 68 · function

```
bool boost::asio::detail::asio_handler_is_continuation(prepend_handler<Handler> * this_handler)
```

Возвращает результат boost_asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–73

```
71 Возвращает boost_asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-1617494"></a>

## boost::asio::async_result::init_wrapper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/prepend.hpp, строка 104 · function

```
void boost::asio::async_result::init_wrapper::operator ()(Handler && handler,std::tuple<Values...> values,Args &&...args)
```

AST · строки 104–112

```
107 Вызывает static_cast<Initiation&&>(*this)( detail::prepend_handler<decay_t<Handler>, Values...>( static_cast<Handler&&>(handler), static_cast<std::tuple<Values...>&&>(values)), static_cast<Args&&>(args)...)
```

<a id="sym-1617495"></a>

## boost::asio::async_result::init_wrapper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/prepend.hpp, строка 115 · function

```
void boost::asio::async_result::init_wrapper::operator ()(Handler && handler,std::tuple<Values...> values,Args &&...args) const
```

AST · строки 115–123

```
118 Вызывает static_cast<const Initiation&>(*this)( detail::prepend_handler<decay_t<Handler>, Values...>( static_cast<Handler&&>(handler), static_cast<std::tuple<Values...>&&>(values)), static_cast<Args&&>(args)...)
```

<a id="sym-1617496"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/prepend.hpp, строка 127 · function

```
decltype(async_initiate<CompletionToken,signature> (declval<init_wrapper<decay_t<Initiation>>> (),token.token_,static_cast<std::tuple<Values...> &&> (token.values_),static_cast<Args &&> (args)...)) boost::asio::async_result::initiate(Initiation && initiation,RawCompletionToken && token,Args &&...args)
```

AST · строки 127–142

```
136 Возвращает async_initiate<CompletionToken, signature>( init_wrapper<decay_t<Initiation>>( static_cast<Initiation&&>(initiation)), token.token_, static_cast<std::tuple<Values...>&&>(token.values_), static_cast<Args&&>(args)...)
```

<a id="sym-1617497"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/prepend.hpp, строка 151 · function

```
Associator<Handler,DefaultCandidate>::type boost::asio::associator::get(const detail::prepend_handler<Handler,Values...> & h)
```

AST · строки 151–155

```
154 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1617498"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/prepend.hpp, строка 157 · function

```
auto boost::asio::associator::get(const detail::prepend_handler<Handler,Values...> & h,const DefaultCandidate & c)
```

AST · строки 157–162

```
161 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1617499"></a>

## boost::asio::detail::read_buffer_seq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 43 · function

```
std::size_t boost::asio::detail::read_buffer_seq(SyncReadStream & s,const MutableBufferSequence & buffers,const MutableBufferIterator &,CompletionCondition completion_condition,boost::system::error_code & ec)
```

AST · строки 43–59

```
47 Записывает в ec значение boost::system::error_code()
48 Объявляет — boost::asio::detail::consuming_buffers<mutable_buffer, MutableBufferSequence, MutableBufferIterator> tmp(buffers);
50 Цикл с условием — while (!tmp.empty())
52   Если (std::size_t max_size = detail::adapt_completion_condition_result( completion_condition(ec, tmp.total_consumed())))
54     Вызывает tmp.consume(s.read_some(tmp.prepare(max_size), ec))
55   Иначе
56     Выходит из ближайшего цикла или switch — break;
58 Возвращает tmp.total_consumed()
```

<a id="sym-1617500"></a>

## boost::asio::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 64 · function

```
std::size_t boost::asio::read(SyncReadStream & s,const MutableBufferSequence & buffers,CompletionCondition completion_condition,boost::system::error_code & ec,constraint_t<is_mutable_buffer_sequence<MutableBufferSequence>::value>,constraint_t<is_completion_condition<CompletionCondition>::value>)
```

AST · строки 64–76

```
73 Возвращает detail::read_buffer_seq(s, buffers, boost::asio::buffer_sequence_begin(buffers), static_cast<CompletionCondition&&>(completion_condition), ec)
```

<a id="sym-1617501"></a>

## boost::asio::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 79 · function

```
std::size_t boost::asio::read(SyncReadStream & s,const MutableBufferSequence & buffers,constraint_t<is_mutable_buffer_sequence<MutableBufferSequence>::value>)
```

AST · строки 79–88

```
84 Объявляет — boost::system::error_code ec;
85 Объявляет — std::size_t bytes_transferred = read(s, buffers, transfer_all(), ec);
86 Вызывает boost::asio::detail::throw_error(ec, "read")
87 Возвращает bytes_transferred
```

<a id="sym-1617502"></a>

## boost::asio::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 91 · function

```
std::size_t boost::asio::read(SyncReadStream & s,const MutableBufferSequence & buffers,boost::system::error_code & ec,constraint_t<is_mutable_buffer_sequence<MutableBufferSequence>::value>)
```

AST · строки 91–98

```
97 Возвращает read(s, buffers, transfer_all(), ec)
```

<a id="sym-1617503"></a>

## boost::asio::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 102 · function

```
std::size_t boost::asio::read(SyncReadStream & s,const MutableBufferSequence & buffers,CompletionCondition completion_condition,constraint_t<is_mutable_buffer_sequence<MutableBufferSequence>::value>,constraint_t<is_completion_condition<CompletionCondition>::value>)
```

AST · строки 102–116

```
111 Объявляет — boost::system::error_code ec;
112 Объявляет — std::size_t bytes_transferred = read(s, buffers, static_cast<CompletionCondition&&>(completion_condition), ec);
114 Вызывает boost::asio::detail::throw_error(ec, "read")
115 Возвращает bytes_transferred
```

<a id="sym-1617504"></a>

## boost::asio::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 122 · function

```
std::size_t boost::asio::read(SyncReadStream & s,DynamicBuffer_v1 && buffers,CompletionCondition completion_condition,boost::system::error_code & ec,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>,constraint_t<is_completion_condition<CompletionCondition>::value>)
```

AST · строки 122–157

```
135 Объявляет — decay_t<DynamicBuffer_v1> b( static_cast<DynamicBuffer_v1&&>(buffers));
138 Записывает в ec значение boost::system::error_code()
139 Объявляет — std::size_t total_transferred = 0;
140 Объявляет — std::size_t max_size = detail::adapt_completion_condition_result( completion_condition(ec, total_transferred));
142 Объявляет — std::size_t bytes_available = std::min<std::size_t>( std::max<std::size_t>(512, b.capacity() - b.size()), std::min<std::size_t>(max_size, b.max_size() - b.size()));
145 Цикл с условием — while (bytes_available > 0)
147   Объявляет — std::size_t bytes_transferred = s.read_some(b.prepare(bytes_available), ec);
148   Вызывает b.commit(bytes_transferred)
149   Обновляет total_transferred операцией += с bytes_transferred
150   Записывает в max_size значение detail::adapt_completion_condition_result( completion_condition(ec, total_transferred))
152   Записывает в bytes_available значение std::min<std::size_t>( std::max<std::size_t>(512, b.capacity() - b.size()), std::min<std::size_t>(max_size, b.max_size() - b.size()))
156 Возвращает total_transferred
```

<a id="sym-1617505"></a>

## boost::asio::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 160 · function

```
std::size_t boost::asio::read(SyncReadStream & s,DynamicBuffer_v1 && buffers,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>)
```

AST · строки 160–174

```
169 Объявляет — boost::system::error_code ec;
170 Объявляет — std::size_t bytes_transferred = read(s, static_cast<DynamicBuffer_v1&&>(buffers), transfer_all(), ec);
172 Вызывает boost::asio::detail::throw_error(ec, "read")
173 Возвращает bytes_transferred
```

<a id="sym-1617506"></a>

## boost::asio::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 177 · function

```
std::size_t boost::asio::read(SyncReadStream & s,DynamicBuffer_v1 && buffers,boost::system::error_code & ec,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>)
```

AST · строки 177–189

```
187 Возвращает read(s, static_cast<DynamicBuffer_v1&&>(buffers), transfer_all(), ec)
```

<a id="sym-1617507"></a>

## boost::asio::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 193 · function

```
std::size_t boost::asio::read(SyncReadStream & s,DynamicBuffer_v1 && buffers,CompletionCondition completion_condition,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>,constraint_t<is_completion_condition<CompletionCondition>::value>)
```

AST · строки 193–212

```
206 Объявляет — boost::system::error_code ec;
207 Объявляет — std::size_t bytes_transferred = read(s, static_cast<DynamicBuffer_v1&&>(buffers), static_cast<CompletionCondition&&>(completion_condition), ec);
210 Вызывает boost::asio::detail::throw_error(ec, "read")
211 Возвращает bytes_transferred
```

<a id="sym-1617508"></a>

## boost::asio::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 219 · function

```
std::size_t boost::asio::read(SyncReadStream & s,boost::asio::basic_streambuf<Allocator> & b,CompletionCondition completion_condition,boost::system::error_code & ec,constraint_t<is_completion_condition<CompletionCondition>::value>)
```

AST · строки 219–228

```
226 Возвращает read(s, basic_streambuf_ref<Allocator>(b), static_cast<CompletionCondition&&>(completion_condition), ec)
```

<a id="sym-1617509"></a>

## boost::asio::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 231 · function

```
std::size_t boost::asio::read(SyncReadStream & s,boost::asio::basic_streambuf<Allocator> & b)
```

AST · строки 231–235

```
234 Возвращает read(s, basic_streambuf_ref<Allocator>(b))
```

<a id="sym-1617510"></a>

## boost::asio::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 238 · function

```
std::size_t boost::asio::read(SyncReadStream & s,boost::asio::basic_streambuf<Allocator> & b,boost::system::error_code & ec)
```

AST · строки 238–243

```
242 Возвращает read(s, basic_streambuf_ref<Allocator>(b), ec)
```

<a id="sym-1617511"></a>

## boost::asio::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 247 · function

```
std::size_t boost::asio::read(SyncReadStream & s,boost::asio::basic_streambuf<Allocator> & b,CompletionCondition completion_condition,constraint_t<is_completion_condition<CompletionCondition>::value>)
```

AST · строки 247–256

```
254 Возвращает read(s, basic_streambuf_ref<Allocator>(b), static_cast<CompletionCondition&&>(completion_condition))
```

<a id="sym-1617512"></a>

## boost::asio::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 264 · function

```
std::size_t boost::asio::read(SyncReadStream & s,DynamicBuffer_v2 buffers,CompletionCondition completion_condition,boost::system::error_code & ec,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>,constraint_t<is_completion_condition<CompletionCondition>::value>)
```

AST · строки 264–297

```
273 Объявляет — DynamicBuffer_v2& b = buffers;
275 Записывает в ec значение boost::system::error_code()
276 Объявляет — std::size_t total_transferred = 0;
277 Объявляет — std::size_t max_size = detail::adapt_completion_condition_result( completion_condition(ec, total_transferred));
279 Объявляет — std::size_t bytes_available = std::min<std::size_t>( std::max<std::size_t>(512, b.capacity() - b.size()), std::min<std::size_t>(max_size, b.max_size() - b.size()));
282 Цикл с условием — while (bytes_available > 0)
284   Объявляет — std::size_t pos = b.size();
285   Вызывает b.grow(bytes_available)
286   Объявляет — std::size_t bytes_transferred = s.read_some( b.data(pos, bytes_available), ec);
288   Вызывает b.shrink(bytes_available - bytes_transferred)
289   Обновляет total_transferred операцией += с bytes_transferred
290   Записывает в max_size значение detail::adapt_completion_condition_result( completion_condition(ec, total_transferred))
292   Записывает в bytes_available значение std::min<std::size_t>( std::max<std::size_t>(512, b.capacity() - b.size()), std::min<std::size_t>(max_size, b.max_size() - b.size()))
296 Возвращает total_transferred
```

<a id="sym-1617513"></a>

## boost::asio::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 300 · function

```
std::size_t boost::asio::read(SyncReadStream & s,DynamicBuffer_v2 buffers,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>)
```

AST · строки 300–310

```
305 Объявляет — boost::system::error_code ec;
306 Объявляет — std::size_t bytes_transferred = read(s, static_cast<DynamicBuffer_v2&&>(buffers), transfer_all(), ec);
308 Вызывает boost::asio::detail::throw_error(ec, "read")
309 Возвращает bytes_transferred
```

<a id="sym-1617514"></a>

## boost::asio::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 313 · function

```
std::size_t boost::asio::read(SyncReadStream & s,DynamicBuffer_v2 buffers,boost::system::error_code & ec,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>)
```

AST · строки 313–321

```
319 Возвращает read(s, static_cast<DynamicBuffer_v2&&>(buffers), transfer_all(), ec)
```

<a id="sym-1617515"></a>

## boost::asio::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 325 · function

```
std::size_t boost::asio::read(SyncReadStream & s,DynamicBuffer_v2 buffers,CompletionCondition completion_condition,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>,constraint_t<is_completion_condition<CompletionCondition>::value>)
```

AST · строки 325–340

```
334 Объявляет — boost::system::error_code ec;
335 Объявляет — std::size_t bytes_transferred = read(s, static_cast<DynamicBuffer_v2&&>(buffers), static_cast<CompletionCondition&&>(completion_condition), ec);
338 Вызывает boost::asio::detail::throw_error(ec, "read")
339 Возвращает bytes_transferred
```

<a id="sym-1617516"></a>

## boost::asio::detail::read_op::read_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 352 · function

```
boost::asio::detail::read_op::read_op(AsyncReadStream & stream,const MutableBufferSequence & buffers,CompletionCondition & completion_condition,ReadHandler & handler)
```

AST · строки 352–362

```
354 Инициализирует — : base_from_cancellation_state<ReadHandler>( handler, enable_partial_cancellation()), base_from_completion_cond<CompletionCondition>(completion_condition), stream_(stream), buffers_(buffers), start_(0), handler_(static_cast<ReadHandler&&>(handler))
361 Пустое тело функции.
```

<a id="sym-1617517"></a>

## boost::asio::detail::read_op::read_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 364 · function

```
boost::asio::detail::read_op::read_op(const read_op & other)
```

AST · строки 364–372

```
365 Инициализирует — : base_from_cancellation_state<ReadHandler>(other), base_from_completion_cond<CompletionCondition>(other), stream_(other.stream_), buffers_(other.buffers_), start_(other.start_), handler_(other.handler_)
371 Пустое тело функции.
```

<a id="sym-1617518"></a>

## boost::asio::detail::read_op::read_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 374 · function

```
boost::asio::detail::read_op::read_op(read_op && other)
```

AST · строки 374–384

```
375 Инициализирует — : base_from_cancellation_state<ReadHandler>( static_cast<base_from_cancellation_state<ReadHandler>&&>(other)), base_from_completion_cond<CompletionCondition>( static_cast<base_from_completion_cond<CompletionCondition>&&>(other)), stream_(other.stream_), buffers_(static_cast<buffers_type&&>(other.buffers_)), start_(other.start_), handler_(static_cast<ReadHandler&&>(other.handler_))
383 Пустое тело функции.
```

<a id="sym-1617519"></a>

## boost::asio::detail::read_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 386 · function

```
void boost::asio::detail::read_op::operator ()(boost::system::error_code ec,std::size_t bytes_transferred,int start=0)
```

AST · строки 386–419

```
389 Объявляет — std::size_t max_size;
390 Выбор ветви — switch (start_ = start)
392   Ветка 1
393     Записывает в max_size значение this->check_for_completion(ec, buffers_.total_consumed())
394     Цикл — for (;;)
397       Вызывает BOOST_ASIO_HANDLER_LOCATION((__FILE__, __LINE__, "async_read"))
398       Вызывает stream_.async_read_some(buffers_.prepare(max_size), static_cast<read_op&&>(*this))
401       Завершает вызов без значения
401       Ветка default
402         Вызывает buffers_.consume(bytes_transferred)
403         Если ((!ec && bytes_transferred == 0) || buffers_.empty())
404           Выходит из ближайшего цикла или switch — break;
405         Записывает в max_size значение this->check_for_completion(ec, buffers_.total_consumed())
406         Если (max_size == 0)
407           Выходит из ближайшего цикла или switch — break;
408         Если (this->cancelled() != cancellation_type::none)
410           Записывает в ec значение error::operation_aborted
411           Выходит из ближайшего цикла или switch — break;
415     Вызывает static_cast<ReadHandler&&>(handler_)( static_cast<const boost::system::error_code&>(ec), static_cast<const std::size_t&>(buffers_.total_consumed()))
```

<a id="sym-1617520"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 434 · function

```
bool boost::asio::detail::asio_handler_is_continuation(read_op<AsyncReadStream,MutableBufferSequence,MutableBufferIterator,CompletionCondition,ReadHandler> * this_handler)
```

AST · строки 434–441

```
438 Возвращает this_handler->start_ == 0 ? true : boost_asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-1617521"></a>

## boost::asio::detail::start_read_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 446 · function

```
void boost::asio::detail::start_read_op(AsyncReadStream & stream,const MutableBufferSequence & buffers,const MutableBufferIterator &,CompletionCondition & completion_condition,ReadHandler & handler)
```

AST · строки 446–454

```
450 Вызывает read_op<AsyncReadStream, MutableBufferSequence, MutableBufferIterator, CompletionCondition, ReadHandler>( stream, buffers, completion_condition, handler)( boost::system::error_code(), 0, 1)
```

<a id="sym-1617522"></a>

## boost::asio::detail::initiate_async_read::initiate_async_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 462 · function

```
boost::asio::detail::initiate_async_read::initiate_async_read(AsyncReadStream & stream)
```

AST · строки 462–465

```
463 Инициализирует — : stream_(stream)
464 Пустое тело функции.
```

<a id="sym-1617523"></a>

## boost::asio::detail::initiate_async_read::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 467 · function

```
executor_type boost::asio::detail::initiate_async_read::get_executor() const
```

Возвращает результат stream_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 467–470

```
469 Возвращает stream_.get_executor()
```

<a id="sym-1617524"></a>

## boost::asio::detail::initiate_async_read::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 474 · function

```
void boost::asio::detail::initiate_async_read::operator ()(ReadHandler && handler,const MutableBufferSequence & buffers,CompletionCondition && completion_cond) const
```

AST с фрагментами · строки 474–487

```
480 Вызывает BOOST_ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
480 Операция — type_check
482 Объявляет — non_const_lvalue<ReadHandler> handler2(handler);
483 Объявляет — non_const_lvalue<CompletionCondition> completion_cond2(completion_cond);
484 Вызывает start_read_op(stream_, buffers, boost::asio::buffer_sequence_begin(buffers), completion_cond2.value, handler2.value)
```

<a id="sym-1617525"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 506 · function

```
Associator<ReadHandler,DefaultCandidate>::type boost::asio::associator::get(const detail::read_op<AsyncReadStream,MutableBufferSequence,MutableBufferIterator,CompletionCondition,ReadHandler> & h)
```

AST · строки 506–511

```
510 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1617526"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 513 · function

```
auto boost::asio::associator::get(const detail::read_op<AsyncReadStream,MutableBufferSequence,MutableBufferIterator,CompletionCondition,ReadHandler> & h,const DefaultCandidate & c)
```

AST · строки 513–520

```
519 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1617527"></a>

## boost::asio::detail::read_dynbuf_v1_op::read_dynbuf_v1_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 537 · function

```
boost::asio::detail::read_dynbuf_v1_op::read_dynbuf_v1_op(AsyncReadStream & stream,BufferSequence && buffers,CompletionCondition & completion_condition,ReadHandler & handler)
```

AST · строки 537–549

```
540 Инициализирует — : base_from_cancellation_state<ReadHandler>( handler, enable_partial_cancellation()), base_from_completion_cond<CompletionCondition>(completion_condition), stream_(stream), buffers_(static_cast<BufferSequence&&>(buffers)), start_(0), total_transferred_(0), handler_(static_cast<ReadHandler&&>(handler))
548 Пустое тело функции.
```

<a id="sym-1617528"></a>

## boost::asio::detail::read_dynbuf_v1_op::read_dynbuf_v1_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 551 · function

```
boost::asio::detail::read_dynbuf_v1_op::read_dynbuf_v1_op(const read_dynbuf_v1_op & other)
```

AST · строки 551–560

```
552 Инициализирует — : base_from_cancellation_state<ReadHandler>(other), base_from_completion_cond<CompletionCondition>(other), stream_(other.stream_), buffers_(other.buffers_), start_(other.start_), total_transferred_(other.total_transferred_), handler_(other.handler_)
559 Пустое тело функции.
```

<a id="sym-1617529"></a>

## boost::asio::detail::read_dynbuf_v1_op::read_dynbuf_v1_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 562 · function

```
boost::asio::detail::read_dynbuf_v1_op::read_dynbuf_v1_op(read_dynbuf_v1_op && other)
```

AST · строки 562–573

```
563 Инициализирует — : base_from_cancellation_state<ReadHandler>( static_cast<base_from_cancellation_state<ReadHandler>&&>(other)), base_from_completion_cond<CompletionCondition>( static_cast<base_from_completion_cond<CompletionCondition>&&>(other)), stream_(other.stream_), buffers_(static_cast<DynamicBuffer_v1&&>(other.buffers_)), start_(other.start_), total_transferred_(other.total_transferred_), handler_(static_cast<ReadHandler&&>(other.handler_))
572 Пустое тело функции.
```

<a id="sym-1617530"></a>

## boost::asio::detail::read_dynbuf_v1_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 575 · function

```
void boost::asio::detail::read_dynbuf_v1_op::operator ()(boost::system::error_code ec,std::size_t bytes_transferred,int start=0)
```

AST · строки 575–617

```
578 Объявляет — std::size_t max_size, bytes_available;
579 Выбор ветви — switch (start_ = start)
581   Ветка 1
582     Записывает в max_size значение this->check_for_completion(ec, total_transferred_)
583     Записывает в bytes_available значение std::min<std::size_t>( std::max<std::size_t>(512, buffers_.capacity() - buffers_.size()), std::min<std::size_t>(max_size, buffers_.max_size() - buffers_.size()))
588     Цикл — for (;;)
591       Вызывает BOOST_ASIO_HANDLER_LOCATION((__FILE__, __LINE__, "async_read"))
592       Вызывает stream_.async_read_some(buffers_.prepare(bytes_available), static_cast<read_dynbuf_v1_op&&>(*this))
595       Завершает вызов без значения
595       Ветка default
596         Обновляет total_transferred_ операцией += с bytes_transferred
597         Вызывает buffers_.commit(bytes_transferred)
598         Записывает в max_size значение this->check_for_completion(ec, total_transferred_)
599         Записывает в bytes_available значение std::min<std::size_t>( std::max<std::size_t>(512, buffers_.capacity() - buffers_.size()), std::min<std::size_t>(max_size, buffers_.max_size() - buffers_.size()))
604         Если ((!ec && bytes_transferred == 0) || bytes_available == 0)
605           Выходит из ближайшего цикла или switch — break;
606         Если (this->cancelled() != cancellation_type::none)
608           Записывает в ec значение error::operation_aborted
609           Выходит из ближайшего цикла или switch — break;
613     Вызывает static_cast<ReadHandler&&>(handler_)( static_cast<const boost::system::error_code&>(ec), static_cast<const std::size_t&>(total_transferred_))
```

<a id="sym-1617531"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 629 · function

```
bool boost::asio::detail::asio_handler_is_continuation(read_dynbuf_v1_op<AsyncReadStream,DynamicBuffer_v1,CompletionCondition,ReadHandler> * this_handler)
```

AST · строки 629–636

```
633 Возвращает this_handler->start_ == 0 ? true : boost_asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-1617532"></a>

## boost::asio::detail::initiate_async_read_dynbuf_v1::initiate_async_read_dynbuf_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 644 · function

```
boost::asio::detail::initiate_async_read_dynbuf_v1::initiate_async_read_dynbuf_v1(AsyncReadStream & stream)
```

AST · строки 644–647

```
645 Инициализирует — : stream_(stream)
646 Пустое тело функции.
```

<a id="sym-1617533"></a>

## boost::asio::detail::initiate_async_read_dynbuf_v1::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 649 · function

```
executor_type boost::asio::detail::initiate_async_read_dynbuf_v1::get_executor() const
```

Возвращает результат stream_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 649–652

```
651 Возвращает stream_.get_executor()
```

<a id="sym-1617534"></a>

## boost::asio::detail::initiate_async_read_dynbuf_v1::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 656 · function

```
void boost::asio::detail::initiate_async_read_dynbuf_v1::operator ()(ReadHandler && handler,DynamicBuffer_v1 && buffers,CompletionCondition && completion_cond) const
```

AST с фрагментами · строки 656–671

```
662 Вызывает BOOST_ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
662 Операция — type_check
664 Объявляет — non_const_lvalue<ReadHandler> handler2(handler);
665 Объявляет — non_const_lvalue<CompletionCondition> completion_cond2(completion_cond);
666 Вызывает read_dynbuf_v1_op<AsyncReadStream, decay_t<DynamicBuffer_v1>, CompletionCondition, decay_t<ReadHandler>>( stream_, static_cast<DynamicBuffer_v1&&>(buffers), completion_cond2.value, handler2.value)( boost::system::error_code(), 0, 1)
```

<a id="sym-1617535"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 690 · function

```
Associator<ReadHandler,DefaultCandidate>::type boost::asio::associator::get(const detail::read_dynbuf_v1_op<AsyncReadStream,DynamicBuffer_v1,CompletionCondition,ReadHandler> & h)
```

AST · строки 690–695

```
694 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1617536"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 697 · function

```
auto boost::asio::associator::get(const detail::read_dynbuf_v1_op<AsyncReadStream,DynamicBuffer_v1,CompletionCondition,ReadHandler> & h,const DefaultCandidate & c)
```

AST · строки 697–704

```
703 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1617537"></a>

## boost::asio::detail::read_dynbuf_v2_op::read_dynbuf_v2_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 721 · function

```
boost::asio::detail::read_dynbuf_v2_op::read_dynbuf_v2_op(AsyncReadStream & stream,BufferSequence && buffers,CompletionCondition & completion_condition,ReadHandler & handler)
```

AST · строки 721–734

```
724 Инициализирует — : base_from_cancellation_state<ReadHandler>( handler, enable_partial_cancellation()), base_from_completion_cond<CompletionCondition>(completion_condition), stream_(stream), buffers_(static_cast<BufferSequence&&>(buffers)), start_(0), total_transferred_(0), bytes_available_(0), handler_(static_cast<ReadHandler&&>(handler))
733 Пустое тело функции.
```

<a id="sym-1617538"></a>

## boost::asio::detail::read_dynbuf_v2_op::read_dynbuf_v2_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 736 · function

```
boost::asio::detail::read_dynbuf_v2_op::read_dynbuf_v2_op(const read_dynbuf_v2_op & other)
```

AST · строки 736–746

```
737 Инициализирует — : base_from_cancellation_state<ReadHandler>(other), base_from_completion_cond<CompletionCondition>(other), stream_(other.stream_), buffers_(other.buffers_), start_(other.start_), total_transferred_(other.total_transferred_), bytes_available_(other.bytes_available_), handler_(other.handler_)
745 Пустое тело функции.
```

<a id="sym-1617539"></a>

## boost::asio::detail::read_dynbuf_v2_op::read_dynbuf_v2_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 748 · function

```
boost::asio::detail::read_dynbuf_v2_op::read_dynbuf_v2_op(read_dynbuf_v2_op && other)
```

AST · строки 748–760

```
749 Инициализирует — : base_from_cancellation_state<ReadHandler>( static_cast<base_from_cancellation_state<ReadHandler>&&>(other)), base_from_completion_cond<CompletionCondition>( static_cast<base_from_completion_cond<CompletionCondition>&&>(other)), stream_(other.stream_), buffers_(static_cast<DynamicBuffer_v2&&>(other.buffers_)), start_(other.start_), total_transferred_(other.total_transferred_), bytes_available_(other.bytes_available_), handler_(static_cast<ReadHandler&&>(other.handler_))
759 Пустое тело функции.
```

<a id="sym-1617540"></a>

## boost::asio::detail::read_dynbuf_v2_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 762 · function

```
void boost::asio::detail::read_dynbuf_v2_op::operator ()(boost::system::error_code ec,std::size_t bytes_transferred,int start=0)
```

AST · строки 762–806

```
765 Объявляет — std::size_t max_size, pos;
766 Выбор ветви — switch (start_ = start)
768   Ветка 1
769     Записывает в max_size значение this->check_for_completion(ec, total_transferred_)
770     Записывает в bytes_available_ значение std::min<std::size_t>( std::max<std::size_t>(512, buffers_.capacity() - buffers_.size()), std::min<std::size_t>(max_size, buffers_.max_size() - buffers_.size()))
775     Цикл — for (;;)
777       Записывает в pos значение buffers_.size()
778       Вызывает buffers_.grow(bytes_available_)
780       Вызывает BOOST_ASIO_HANDLER_LOCATION((__FILE__, __LINE__, "async_read"))
781       Вызывает stream_.async_read_some(buffers_.data(pos, bytes_available_), static_cast<read_dynbuf_v2_op&&>(*this))
784       Завершает вызов без значения
784       Ветка default
785         Обновляет total_transferred_ операцией += с bytes_transferred
786         Вызывает buffers_.shrink(bytes_available_ - bytes_transferred)
787         Записывает в max_size значение this->check_for_completion(ec, total_transferred_)
788         Записывает в bytes_available_ значение std::min<std::size_t>( std::max<std::size_t>(512, buffers_.capacity() - buffers_.size()), std::min<std::size_t>(max_size, buffers_.max_size() - buffers_.size()))
793         Если ((!ec && bytes_transferred == 0) || bytes_available_ == 0)
794           Выходит из ближайшего цикла или switch — break;
795         Если (this->cancelled() != cancellation_type::none)
797           Записывает в ec значение error::operation_aborted
798           Выходит из ближайшего цикла или switch — break;
802     Вызывает static_cast<ReadHandler&&>(handler_)( static_cast<const boost::system::error_code&>(ec), static_cast<const std::size_t&>(total_transferred_))
```

<a id="sym-1617541"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 819 · function

```
bool boost::asio::detail::asio_handler_is_continuation(read_dynbuf_v2_op<AsyncReadStream,DynamicBuffer_v2,CompletionCondition,ReadHandler> * this_handler)
```

AST · строки 819–826

```
823 Возвращает this_handler->start_ == 0 ? true : boost_asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-1617542"></a>

## boost::asio::detail::initiate_async_read_dynbuf_v2::initiate_async_read_dynbuf_v2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 834 · function

```
boost::asio::detail::initiate_async_read_dynbuf_v2::initiate_async_read_dynbuf_v2(AsyncReadStream & stream)
```

AST · строки 834–837

```
835 Инициализирует — : stream_(stream)
836 Пустое тело функции.
```

<a id="sym-1617543"></a>

## boost::asio::detail::initiate_async_read_dynbuf_v2::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 839 · function

```
executor_type boost::asio::detail::initiate_async_read_dynbuf_v2::get_executor() const
```

Возвращает результат stream_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 839–842

```
841 Возвращает stream_.get_executor()
```

<a id="sym-1617544"></a>

## boost::asio::detail::initiate_async_read_dynbuf_v2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 846 · function

```
void boost::asio::detail::initiate_async_read_dynbuf_v2::operator ()(ReadHandler && handler,DynamicBuffer_v2 && buffers,CompletionCondition && completion_cond) const
```

AST с фрагментами · строки 846–861

```
852 Вызывает BOOST_ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
852 Операция — type_check
854 Объявляет — non_const_lvalue<ReadHandler> handler2(handler);
855 Объявляет — non_const_lvalue<CompletionCondition> completion_cond2(completion_cond);
856 Вызывает read_dynbuf_v2_op<AsyncReadStream, decay_t<DynamicBuffer_v2>, CompletionCondition, decay_t<ReadHandler>>( stream_, static_cast<DynamicBuffer_v2&&>(buffers), completion_cond2.value, handler2.value)( boost::system::error_code(), 0, 1)
```

<a id="sym-1617545"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 880 · function

```
Associator<ReadHandler,DefaultCandidate>::type boost::asio::associator::get(const detail::read_dynbuf_v2_op<AsyncReadStream,DynamicBuffer_v2,CompletionCondition,ReadHandler> & h)
```

AST · строки 880–885

```
884 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1617546"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read.hpp, строка 887 · function

```
auto boost::asio::associator::get(const detail::read_dynbuf_v2_op<AsyncReadStream,DynamicBuffer_v2,CompletionCondition,ReadHandler> & h,const DefaultCandidate & c)
```

AST · строки 887–894

```
893 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1617547"></a>

## boost::asio::detail::read_at_buffer_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_at.hpp, строка 43 · function

```
std::size_t boost::asio::detail::read_at_buffer_sequence(SyncRandomAccessReadDevice & d,uint64_t offset,const MutableBufferSequence & buffers,const MutableBufferIterator &,CompletionCondition completion_condition,boost::system::error_code & ec)
```

AST · строки 43–63

```
48 Записывает в ec значение boost::system::error_code()
49 Объявляет — boost::asio::detail::consuming_buffers<mutable_buffer, MutableBufferSequence, MutableBufferIterator> tmp(buffers);
51 Цикл с условием — while (!tmp.empty())
53   Если (std::size_t max_size = detail::adapt_completion_condition_result( completion_condition(ec, tmp.total_consumed())))
56     Вызывает tmp.consume(d.read_some_at(offset + tmp.total_consumed(), tmp.prepare(max_size), ec))
59   Иначе
60     Выходит из ближайшего цикла или switch — break;
62 Возвращает tmp.total_consumed()
```

<a id="sym-1617548"></a>

## boost::asio::read_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_at.hpp, строка 68 · function

```
std::size_t boost::asio::read_at(SyncRandomAccessReadDevice & d,uint64_t offset,const MutableBufferSequence & buffers,CompletionCondition completion_condition,boost::system::error_code & ec,constraint_t<is_completion_condition<CompletionCondition>::value>)
```

AST · строки 68–78

```
75 Возвращает detail::read_at_buffer_sequence(d, offset, buffers, boost::asio::buffer_sequence_begin(buffers), static_cast<CompletionCondition&&>(completion_condition), ec)
```

<a id="sym-1617549"></a>

## boost::asio::read_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_at.hpp, строка 81 · function

```
std::size_t boost::asio::read_at(SyncRandomAccessReadDevice & d,uint64_t offset,const MutableBufferSequence & buffers)
```

AST · строки 81–89

```
84 Объявляет — boost::system::error_code ec;
85 Объявляет — std::size_t bytes_transferred = read_at( d, offset, buffers, transfer_all(), ec);
87 Вызывает boost::asio::detail::throw_error(ec, "read_at")
88 Возвращает bytes_transferred
```

<a id="sym-1617550"></a>

## boost::asio::read_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_at.hpp, строка 92 · function

```
std::size_t boost::asio::read_at(SyncRandomAccessReadDevice & d,uint64_t offset,const MutableBufferSequence & buffers,boost::system::error_code & ec)
```

AST · строки 92–97

```
96 Возвращает read_at(d, offset, buffers, transfer_all(), ec)
```

<a id="sym-1617551"></a>

## boost::asio::read_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_at.hpp, строка 101 · function

```
std::size_t boost::asio::read_at(SyncRandomAccessReadDevice & d,uint64_t offset,const MutableBufferSequence & buffers,CompletionCondition completion_condition,constraint_t<is_completion_condition<CompletionCondition>::value>)
```

AST · строки 101–113

```
108 Объявляет — boost::system::error_code ec;
109 Объявляет — std::size_t bytes_transferred = read_at(d, offset, buffers, static_cast<CompletionCondition&&>(completion_condition), ec);
111 Вызывает boost::asio::detail::throw_error(ec, "read_at")
112 Возвращает bytes_transferred
```

<a id="sym-1617552"></a>

## boost::asio::read_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_at.hpp, строка 120 · function

```
std::size_t boost::asio::read_at(SyncRandomAccessReadDevice & d,uint64_t offset,boost::asio::basic_streambuf<Allocator> & b,CompletionCondition completion_condition,boost::system::error_code & ec,constraint_t<is_completion_condition<CompletionCondition>::value>)
```

AST · строки 120–143

```
127 Записывает в ec значение boost::system::error_code()
128 Объявляет — std::size_t total_transferred = 0;
129 Объявляет — std::size_t max_size = detail::adapt_completion_condition_result( completion_condition(ec, total_transferred));
131 Объявляет — std::size_t bytes_available = read_size_helper(b, max_size);
132 Цикл с условием — while (bytes_available > 0)
134   Объявляет — std::size_t bytes_transferred = d.read_some_at( offset + total_transferred, b.prepare(bytes_available), ec);
136   Вызывает b.commit(bytes_transferred)
137   Обновляет total_transferred операцией += с bytes_transferred
138   Записывает в max_size значение detail::adapt_completion_condition_result( completion_condition(ec, total_transferred))
140   Записывает в bytes_available значение read_size_helper(b, max_size)
142 Возвращает total_transferred
```

<a id="sym-1617553"></a>

## boost::asio::read_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_at.hpp, строка 146 · function

```
std::size_t boost::asio::read_at(SyncRandomAccessReadDevice & d,uint64_t offset,boost::asio::basic_streambuf<Allocator> & b)
```

AST · строки 146–154

```
149 Объявляет — boost::system::error_code ec;
150 Объявляет — std::size_t bytes_transferred = read_at( d, offset, b, transfer_all(), ec);
152 Вызывает boost::asio::detail::throw_error(ec, "read_at")
153 Возвращает bytes_transferred
```

<a id="sym-1617554"></a>

## boost::asio::read_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_at.hpp, строка 157 · function

```
std::size_t boost::asio::read_at(SyncRandomAccessReadDevice & d,uint64_t offset,boost::asio::basic_streambuf<Allocator> & b,boost::system::error_code & ec)
```

AST · строки 157–162

```
161 Возвращает read_at(d, offset, b, transfer_all(), ec)
```

<a id="sym-1617555"></a>

## boost::asio::read_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_at.hpp, строка 166 · function

```
std::size_t boost::asio::read_at(SyncRandomAccessReadDevice & d,uint64_t offset,boost::asio::basic_streambuf<Allocator> & b,CompletionCondition completion_condition,constraint_t<is_completion_condition<CompletionCondition>::value>)
```

AST · строки 166–178

```
173 Объявляет — boost::system::error_code ec;
174 Объявляет — std::size_t bytes_transferred = read_at(d, offset, b, static_cast<CompletionCondition&&>(completion_condition), ec);
176 Вызывает boost::asio::detail::throw_error(ec, "read_at")
177 Возвращает bytes_transferred
```

<a id="sym-1617556"></a>

## boost::asio::detail::read_at_op::read_at_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_at.hpp, строка 193 · function

```
boost::asio::detail::read_at_op::read_at_op(AsyncRandomAccessReadDevice & device,uint64_t offset,const MutableBufferSequence & buffers,CompletionCondition & completion_condition,ReadHandler & handler)
```

AST · строки 193–205

```
196 Инициализирует — : base_from_cancellation_state<ReadHandler>( handler, enable_partial_cancellation()), base_from_completion_cond<CompletionCondition>(completion_condition), device_(device), offset_(offset), buffers_(buffers), start_(0), handler_(static_cast<ReadHandler&&>(handler))
204 Пустое тело функции.
```

<a id="sym-1617557"></a>

## boost::asio::detail::read_at_op::read_at_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_at.hpp, строка 207 · function

```
boost::asio::detail::read_at_op::read_at_op(const read_at_op & other)
```

AST · строки 207–216

```
208 Инициализирует — : base_from_cancellation_state<ReadHandler>(other), base_from_completion_cond<CompletionCondition>(other), device_(other.device_), offset_(other.offset_), buffers_(other.buffers_), start_(other.start_), handler_(other.handler_)
215 Пустое тело функции.
```

<a id="sym-1617558"></a>

## boost::asio::detail::read_at_op::read_at_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_at.hpp, строка 218 · function

```
boost::asio::detail::read_at_op::read_at_op(read_at_op && other)
```

AST · строки 218–229

```
219 Инициализирует — : base_from_cancellation_state<ReadHandler>( static_cast<base_from_cancellation_state<ReadHandler>&&>(other)), base_from_completion_cond<CompletionCondition>( static_cast<base_from_completion_cond<CompletionCondition>&&>(other)), device_(other.device_), offset_(other.offset_), buffers_(static_cast<buffers_type&&>(other.buffers_)), start_(other.start_), handler_(static_cast<ReadHandler&&>(other.handler_))
228 Пустое тело функции.
```

<a id="sym-1617559"></a>

## boost::asio::detail::read_at_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_at.hpp, строка 231 · function

```
void boost::asio::detail::read_at_op::operator ()(boost::system::error_code ec,std::size_t bytes_transferred,int start=0)
```

AST · строки 231–265

```
234 Объявляет — std::size_t max_size;
235 Выбор ветви — switch (start_ = start)
237   Ветка 1
238     Записывает в max_size значение this->check_for_completion(ec, buffers_.total_consumed())
239     Цикл — for (;;)
242       Вызывает BOOST_ASIO_HANDLER_LOCATION((__FILE__, __LINE__, "async_read_at"))
243       Вызывает device_.async_read_some_at( offset_ + buffers_.total_consumed(), buffers_.prepare(max_size), static_cast<read_at_op&&>(*this))
247       Завершает вызов без значения
247       Ветка default
248         Вызывает buffers_.consume(bytes_transferred)
249         Если ((!ec && bytes_transferred == 0) || buffers_.empty())
250           Выходит из ближайшего цикла или switch — break;
251         Записывает в max_size значение this->check_for_completion(ec, buffers_.total_consumed())
252         Если (max_size == 0)
253           Выходит из ближайшего цикла или switch — break;
254         Если (this->cancelled() != cancellation_type::none)
256           Записывает в ec значение boost::asio::error::operation_aborted
257           Выходит из ближайшего цикла или switch — break;
261     Вызывает static_cast<ReadHandler&&>(handler_)( static_cast<const boost::system::error_code&>(ec), static_cast<const std::size_t&>(buffers_.total_consumed()))
```

<a id="sym-1617560"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_at.hpp, строка 281 · function

```
bool boost::asio::detail::asio_handler_is_continuation(read_at_op<AsyncRandomAccessReadDevice,MutableBufferSequence,MutableBufferIterator,CompletionCondition,ReadHandler> * this_handler)
```

AST · строки 281–288

```
285 Возвращает this_handler->start_ == 0 ? true : boost_asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-1617561"></a>

## boost::asio::detail::start_read_at_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_at.hpp, строка 293 · function

```
void boost::asio::detail::start_read_at_op(AsyncRandomAccessReadDevice & d,uint64_t offset,const MutableBufferSequence & buffers,const MutableBufferIterator &,CompletionCondition & completion_condition,ReadHandler & handler)
```

AST · строки 293–302

```
298 Вызывает detail::read_at_op<AsyncRandomAccessReadDevice, MutableBufferSequence, MutableBufferIterator, CompletionCondition, ReadHandler>( d, offset, buffers, completion_condition, handler)( boost::system::error_code(), 0, 1)
```

<a id="sym-1617562"></a>

## boost::asio::detail::initiate_async_read_at::initiate_async_read_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_at.hpp, строка 310 · function

```
boost::asio::detail::initiate_async_read_at::initiate_async_read_at(AsyncRandomAccessReadDevice & device)
```

AST · строки 310–313

```
311 Инициализирует — : device_(device)
312 Пустое тело функции.
```

<a id="sym-1617563"></a>

## boost::asio::detail::initiate_async_read_at::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_at.hpp, строка 315 · function

```
executor_type boost::asio::detail::initiate_async_read_at::get_executor() const
```

Возвращает результат device_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 315–318

```
317 Возвращает device_.get_executor()
```

<a id="sym-1617564"></a>

## boost::asio::detail::initiate_async_read_at::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_at.hpp, строка 322 · function

```
void boost::asio::detail::initiate_async_read_at::operator ()(ReadHandler && handler,uint64_t offset,const MutableBufferSequence & buffers,CompletionCondition && completion_cond) const
```

AST с фрагментами · строки 322–335

```
328 Вызывает BOOST_ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
328 Операция — type_check
330 Объявляет — non_const_lvalue<ReadHandler> handler2(handler);
331 Объявляет — non_const_lvalue<CompletionCondition> completion_cond2(completion_cond);
332 Вызывает start_read_at_op(device_, offset, buffers, boost::asio::buffer_sequence_begin(buffers), completion_cond2.value, handler2.value)
```

<a id="sym-1617565"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_at.hpp, строка 354 · function

```
Associator<ReadHandler,DefaultCandidate>::type boost::asio::associator::get(const detail::read_at_op<AsyncRandomAccessReadDevice,MutableBufferSequence,MutableBufferIterator,CompletionCondition,ReadHandler> & h)
```

AST · строки 354–360

```
359 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1617566"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_at.hpp, строка 362 · function

```
auto boost::asio::associator::get(const detail::read_at_op<AsyncRandomAccessReadDevice,MutableBufferSequence,MutableBufferIterator,CompletionCondition,ReadHandler> & h,const DefaultCandidate & c)
```

AST · строки 362–370

```
369 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1617567"></a>

## boost::asio::detail::read_at_streambuf_op::read_at_streambuf_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_at.hpp, строка 387 · function

```
boost::asio::detail::read_at_streambuf_op::read_at_streambuf_op(AsyncRandomAccessReadDevice & device,uint64_t offset,basic_streambuf<Allocator> & streambuf,CompletionCondition & completion_condition,ReadHandler & handler)
```

AST · строки 387–400

```
390 Инициализирует — : base_from_cancellation_state<ReadHandler>( handler, enable_partial_cancellation()), base_from_completion_cond<CompletionCondition>(completion_condition), device_(device), offset_(offset), streambuf_(streambuf), start_(0), total_transferred_(0), handler_(static_cast<ReadHandler&&>(handler))
399 Пустое тело функции.
```

<a id="sym-1617568"></a>

## boost::asio::detail::read_at_streambuf_op::read_at_streambuf_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_at.hpp, строка 402 · function

```
boost::asio::detail::read_at_streambuf_op::read_at_streambuf_op(const read_at_streambuf_op & other)
```

AST · строки 402–412

```
403 Инициализирует — : base_from_cancellation_state<ReadHandler>(other), base_from_completion_cond<CompletionCondition>(other), device_(other.device_), offset_(other.offset_), streambuf_(other.streambuf_), start_(other.start_), total_transferred_(other.total_transferred_), handler_(other.handler_)
411 Пустое тело функции.
```

<a id="sym-1617569"></a>

## boost::asio::detail::read_at_streambuf_op::read_at_streambuf_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_at.hpp, строка 414 · function

```
boost::asio::detail::read_at_streambuf_op::read_at_streambuf_op(read_at_streambuf_op && other)
```

AST · строки 414–426

```
415 Инициализирует — : base_from_cancellation_state<ReadHandler>( static_cast<base_from_cancellation_state<ReadHandler>&&>(other)), base_from_completion_cond<CompletionCondition>( static_cast<base_from_completion_cond<CompletionCondition>&&>(other)), device_(other.device_), offset_(other.offset_), streambuf_(other.streambuf_), start_(other.start_), total_transferred_(other.total_transferred_), handler_(static_cast<ReadHandler&&>(other.handler_))
425 Пустое тело функции.
```

<a id="sym-1617570"></a>

## boost::asio::detail::read_at_streambuf_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_at.hpp, строка 428 · function

```
void boost::asio::detail::read_at_streambuf_op::operator ()(boost::system::error_code ec,std::size_t bytes_transferred,int start=0)
```

AST · строки 428–463

```
431 Объявляет — std::size_t max_size, bytes_available;
432 Выбор ветви — switch (start_ = start)
434   Ветка 1
435     Записывает в max_size значение this->check_for_completion(ec, total_transferred_)
436     Записывает в bytes_available значение read_size_helper(streambuf_, max_size)
437     Цикл — for (;;)
440       Вызывает BOOST_ASIO_HANDLER_LOCATION((__FILE__, __LINE__, "async_read_at"))
441       Вызывает device_.async_read_some_at(offset_ + total_transferred_, streambuf_.prepare(bytes_available), static_cast<read_at_streambuf_op&&>(*this))
445       Завершает вызов без значения
445       Ветка default
446         Обновляет total_transferred_ операцией += с bytes_transferred
447         Вызывает streambuf_.commit(bytes_transferred)
448         Записывает в max_size значение this->check_for_completion(ec, total_transferred_)
449         Записывает в bytes_available значение read_size_helper(streambuf_, max_size)
450         Если ((!ec && bytes_transferred == 0) || bytes_available == 0)
451           Выходит из ближайшего цикла или switch — break;
452         Если (this->cancelled() != cancellation_type::none)
454           Записывает в ec значение boost::asio::error::operation_aborted
455           Выходит из ближайшего цикла или switch — break;
459     Вызывает static_cast<ReadHandler&&>(handler_)( static_cast<const boost::system::error_code&>(ec), static_cast<const std::size_t&>(total_transferred_))
```

<a id="sym-1617571"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_at.hpp, строка 476 · function

```
bool boost::asio::detail::asio_handler_is_continuation(read_at_streambuf_op<AsyncRandomAccessReadDevice,Allocator,CompletionCondition,ReadHandler> * this_handler)
```

AST · строки 476–483

```
480 Возвращает this_handler->start_ == 0 ? true : boost_asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-1617572"></a>

## boost::asio::detail::initiate_async_read_at_streambuf::initiate_async_read_at_streambuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_at.hpp, строка 491 · function

```
boost::asio::detail::initiate_async_read_at_streambuf::initiate_async_read_at_streambuf(AsyncRandomAccessReadDevice & device)
```

AST · строки 491–495

```
493 Инициализирует — : device_(device)
494 Пустое тело функции.
```

<a id="sym-1617573"></a>

## boost::asio::detail::initiate_async_read_at_streambuf::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_at.hpp, строка 497 · function

```
executor_type boost::asio::detail::initiate_async_read_at_streambuf::get_executor() const
```

Возвращает результат device_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 497–500

```
499 Возвращает device_.get_executor()
```

<a id="sym-1617574"></a>

## boost::asio::detail::initiate_async_read_at_streambuf::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_at.hpp, строка 504 · function

```
void boost::asio::detail::initiate_async_read_at_streambuf::operator ()(ReadHandler && handler,uint64_t offset,basic_streambuf<Allocator> * b,CompletionCondition && completion_cond) const
```

AST с фрагментами · строки 504–518

```
510 Вызывает BOOST_ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
510 Операция — type_check
512 Объявляет — non_const_lvalue<ReadHandler> handler2(handler);
513 Объявляет — non_const_lvalue<CompletionCondition> completion_cond2(completion_cond);
514 Вызывает read_at_streambuf_op<AsyncRandomAccessReadDevice, Allocator, CompletionCondition, decay_t<ReadHandler>>( device_, offset, *b, completion_cond2.value, handler2.value)( boost::system::error_code(), 0, 1)
```

<a id="sym-1617575"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_at.hpp, строка 537 · function

```
Associator<ReadHandler,DefaultCandidate>::type boost::asio::associator::get(const detail::read_at_streambuf_op<AsyncRandomAccessReadDevice,Executor,CompletionCondition,ReadHandler> & h)
```

AST · строки 537–542

```
541 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1617576"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_at.hpp, строка 544 · function

```
auto boost::asio::associator::get(const detail::read_at_streambuf_op<AsyncRandomAccessReadDevice,Executor,CompletionCondition,ReadHandler> & h,const DefaultCandidate & c)
```

AST · строки 544–551

```
550 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1617577"></a>

## boost::asio::detail::partial_search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 48 · function

```
std::pair<Iterator1,bool> boost::asio::detail::partial_search(Iterator1 first1,Iterator1 last1,Iterator2 first2,Iterator2 last2)
```

AST · строки 48–71

```
51 Цикл — for (Iterator1 iter1 = first1; iter1 != last1; ++iter1)
53   Объявляет — Iterator1 test_iter1 = iter1;
54   Объявляет — Iterator2 test_iter2 = first2;
55   Цикл — for (;; ++test_iter1, ++test_iter2)
57     Если (test_iter2 == last2)
58       Возвращает std::make_pair(iter1, true)
59     Если (test_iter1 == last1)
61       Если (test_iter2 != first2)
62         Возвращает std::make_pair(iter1, false)
63       Иначе
64         Выходит из ближайшего цикла или switch — break;
66     Если (*test_iter1 != *test_iter2)
67       Выходит из ближайшего цикла или switch — break;
70 Возвращает std::make_pair(last1, false)
```

<a id="sym-1617578"></a>

## boost::asio::detail::regex_match_flags::operator T

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 78 · function

```
boost::asio::detail::regex_match_flags::operator T() const
```

Границы Ctags · строки 78–81

```
80 Возвращает T::match_default | T::match_partial
```

<a id="sym-1617579"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 90 · function

```
std::size_t boost::asio::read_until(SyncReadStream & s,DynamicBuffer_v1 && buffers,char delim,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>)
```

AST · строки 90–104

```
99 Объявляет — boost::system::error_code ec;
100 Объявляет — std::size_t bytes_transferred = read_until(s, static_cast<DynamicBuffer_v1&&>(buffers), delim, ec);
102 Вызывает boost::asio::detail::throw_error(ec, "read_until")
103 Возвращает bytes_transferred
```

<a id="sym-1617580"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 107 · function

```
std::size_t boost::asio::read_until(SyncReadStream & s,DynamicBuffer_v1 && buffers,char delim,boost::system::error_code & ec,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>)
```

AST · строки 107–160

```
117 Объявляет — decay_t<DynamicBuffer_v1> b( static_cast<DynamicBuffer_v1&&>(buffers));
120 Объявляет — std::size_t search_position = 0;
121 Цикл — for (;;)
124   Операция — typedef typename DynamicBuffer_v1::const_buffers_type buffers_type;
125   Операция — typedef buffers_iterator<buffers_type> iterator;
126   Объявляет — buffers_type data_buffers = b.data();
127   Объявляет — iterator begin = iterator::begin(data_buffers);
128   Объявляет — iterator start_pos = begin + search_position;
129   Объявляет — iterator end = iterator::end(data_buffers);
132   Объявляет — iterator iter = std::find(start_pos, end, delim);
133   Если (iter != end)
136     Записывает в ec значение boost::system::error_code()
137     Возвращает iter - begin + 1
139   Иначе
142     Записывает в search_position значение end - begin
146   Если (b.size() == b.max_size())
148     Записывает в ec значение error::not_found
149     Возвращает 0
153   Объявляет — std::size_t bytes_to_read = std::min<std::size_t>( std::max<std::size_t>(512, b.capacity() - b.size()), std::min<std::size_t>(65536, b.max_size() - b.size()));
156   Вызывает b.commit(s.read_some(b.prepare(bytes_to_read), ec))
157   Если (ec)
158     Возвращает 0
```

<a id="sym-1617581"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 163 · function

```
std::size_t boost::asio::read_until(SyncReadStream & s,DynamicBuffer_v1 && buffers,BOOST_ASIO_STRING_VIEW_PARAM delim,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>)
```

AST · строки 163–178

```
173 Объявляет — boost::system::error_code ec;
174 Объявляет — std::size_t bytes_transferred = read_until(s, static_cast<DynamicBuffer_v1&&>(buffers), delim, ec);
176 Вызывает boost::asio::detail::throw_error(ec, "read_until")
177 Возвращает bytes_transferred
```

<a id="sym-1617582"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 181 · function

```
std::size_t boost::asio::read_until(SyncReadStream & s,DynamicBuffer_v1 && buffers,BOOST_ASIO_STRING_VIEW_PARAM delim,boost::system::error_code & ec,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>)
```

AST · строки 181–243

```
191 Объявляет — decay_t<DynamicBuffer_v1> b( static_cast<DynamicBuffer_v1&&>(buffers));
194 Объявляет — std::size_t search_position = 0;
195 Цикл — for (;;)
198   Операция — typedef typename DynamicBuffer_v1::const_buffers_type buffers_type;
199   Операция — typedef buffers_iterator<buffers_type> iterator;
200   Объявляет — buffers_type data_buffers = b.data();
201   Объявляет — iterator begin = iterator::begin(data_buffers);
202   Объявляет — iterator start_pos = begin + search_position;
203   Объявляет — iterator end = iterator::end(data_buffers);
206   Объявляет — std::pair<iterator, bool> result = detail::partial_search( start_pos, end, delim.begin(), delim.end());
208   Если (result.first != end)
210     Если (result.second)
213       Записывает в ec значение boost::system::error_code()
214       Возвращает result.first - begin + delim.length()
216     Иначе
219       Записывает в search_position значение result.first - begin
222   Иначе
225     Записывает в search_position значение end - begin
229   Если (b.size() == b.max_size())
231     Записывает в ec значение error::not_found
232     Возвращает 0
236   Объявляет — std::size_t bytes_to_read = std::min<std::size_t>( std::max<std::size_t>(512, b.capacity() - b.size()), std::min<std::size_t>(65536, b.max_size() - b.size()));
239   Вызывает b.commit(s.read_some(b.prepare(bytes_to_read), ec))
240   Если (ec)
241     Возвращает 0
```

<a id="sym-1617583"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 249 · function

```
std::size_t boost::asio::read_until(SyncReadStream & s,DynamicBuffer_v1 && buffers,const boost::basic_regex<char,Traits> & expr,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>)
```

AST · строки 249–263

```
258 Объявляет — boost::system::error_code ec;
259 Объявляет — std::size_t bytes_transferred = read_until(s, static_cast<DynamicBuffer_v1&&>(buffers), expr, ec);
261 Вызывает boost::asio::detail::throw_error(ec, "read_until")
262 Возвращает bytes_transferred
```

<a id="sym-1617584"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 266 · function

```
std::size_t boost::asio::read_until(SyncReadStream & s,DynamicBuffer_v1 && buffers,const boost::basic_regex<char,Traits> & expr,boost::system::error_code & ec,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>)
```

AST · строки 266–329

```
275 Объявляет — decay_t<DynamicBuffer_v1> b( static_cast<DynamicBuffer_v1&&>(buffers));
278 Объявляет — std::size_t search_position = 0;
279 Цикл — for (;;)
282   Операция — typedef typename DynamicBuffer_v1::const_buffers_type buffers_type;
283   Операция — typedef buffers_iterator<buffers_type> iterator;
284   Объявляет — buffers_type data_buffers = b.data();
285   Объявляет — iterator begin = iterator::begin(data_buffers);
286   Объявляет — iterator start_pos = begin + search_position;
287   Объявляет — iterator end = iterator::end(data_buffers);
290   Объявляет — boost::match_results<iterator, typename std::vector<boost::sub_match<iterator>>::allocator_type> match_results;
293   Если (regex_search(start_pos, end, match_results, expr, detail::regex_match_flags()))
296     Если (match_results[0].matched)
299       Записывает в ec значение boost::system::error_code()
300       Возвращает match_results[0].second - begin
302     Иначе
305       Записывает в search_position значение match_results[0].first - begin
308   Иначе
311     Записывает в search_position значение end - begin
315   Если (b.size() == b.max_size())
317     Записывает в ec значение error::not_found
318     Возвращает 0
322   Объявляет — std::size_t bytes_to_read = std::min<std::size_t>( std::max<std::size_t>(512, b.capacity() - b.size()), std::min<std::size_t>(65536, b.max_size() - b.size()));
325   Вызывает b.commit(s.read_some(b.prepare(bytes_to_read), ec))
326   Если (ec)
327     Возвращает 0
```

<a id="sym-1617585"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 335 · function

```
std::size_t boost::asio::read_until(SyncReadStream & s,DynamicBuffer_v1 && buffers,MatchCondition match_condition,constraint_t<is_match_condition<MatchCondition>::value>,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>)
```

AST · строки 335–354

```
348 Объявляет — boost::system::error_code ec;
349 Объявляет — std::size_t bytes_transferred = read_until(s, static_cast<DynamicBuffer_v1&&>(buffers), match_condition, ec);
352 Вызывает boost::asio::detail::throw_error(ec, "read_until")
353 Возвращает bytes_transferred
```

<a id="sym-1617586"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 358 · function

```
std::size_t boost::asio::read_until(SyncReadStream & s,DynamicBuffer_v1 && buffers,MatchCondition match_condition,boost::system::error_code & ec,constraint_t<is_match_condition<MatchCondition>::value>,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>)
```

AST · строки 358–419

```
371 Объявляет — decay_t<DynamicBuffer_v1> b( static_cast<DynamicBuffer_v1&&>(buffers));
374 Объявляет — std::size_t search_position = 0;
375 Цикл — for (;;)
378   Операция — typedef typename DynamicBuffer_v1::const_buffers_type buffers_type;
379   Операция — typedef buffers_iterator<buffers_type> iterator;
380   Объявляет — buffers_type data_buffers = b.data();
381   Объявляет — iterator begin = iterator::begin(data_buffers);
382   Объявляет — iterator start_pos = begin + search_position;
383   Объявляет — iterator end = iterator::end(data_buffers);
386   Объявляет — std::pair<iterator, bool> result = match_condition(start_pos, end);
387   Если (result.second)
390     Записывает в ec значение boost::system::error_code()
391     Возвращает result.first - begin
393   Иначе
393     Если (result.first != end)
396       Записывает в search_position значение result.first - begin
398     Иначе
401       Записывает в search_position значение end - begin
405   Если (b.size() == b.max_size())
407     Записывает в ec значение error::not_found
408     Возвращает 0
412   Объявляет — std::size_t bytes_to_read = std::min<std::size_t>( std::max<std::size_t>(512, b.capacity() - b.size()), std::min<std::size_t>(65536, b.max_size() - b.size()));
415   Вызывает b.commit(s.read_some(b.prepare(bytes_to_read), ec))
416   Если (ec)
417     Возвращает 0
```

<a id="sym-1617587"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 424 · function

```
std::size_t boost::asio::read_until(SyncReadStream & s,boost::asio::basic_streambuf<Allocator> & b,char delim)
```

AST · строки 424–428

```
427 Возвращает read_until(s, basic_streambuf_ref<Allocator>(b), delim)
```

<a id="sym-1617588"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 431 · function

```
std::size_t boost::asio::read_until(SyncReadStream & s,boost::asio::basic_streambuf<Allocator> & b,char delim,boost::system::error_code & ec)
```

AST · строки 431–436

```
435 Возвращает read_until(s, basic_streambuf_ref<Allocator>(b), delim, ec)
```

<a id="sym-1617589"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 439 · function

```
std::size_t boost::asio::read_until(SyncReadStream & s,boost::asio::basic_streambuf<Allocator> & b,BOOST_ASIO_STRING_VIEW_PARAM delim)
```

AST · строки 439–444

```
443 Возвращает read_until(s, basic_streambuf_ref<Allocator>(b), delim)
```

<a id="sym-1617590"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 447 · function

```
std::size_t boost::asio::read_until(SyncReadStream & s,boost::asio::basic_streambuf<Allocator> & b,BOOST_ASIO_STRING_VIEW_PARAM delim,boost::system::error_code & ec)
```

AST · строки 447–452

```
451 Возвращает read_until(s, basic_streambuf_ref<Allocator>(b), delim, ec)
```

<a id="sym-1617591"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 457 · function

```
std::size_t boost::asio::read_until(SyncReadStream & s,boost::asio::basic_streambuf<Allocator> & b,const boost::basic_regex<char,Traits> & expr)
```

AST · строки 457–462

```
461 Возвращает read_until(s, basic_streambuf_ref<Allocator>(b), expr)
```

<a id="sym-1617592"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 465 · function

```
std::size_t boost::asio::read_until(SyncReadStream & s,boost::asio::basic_streambuf<Allocator> & b,const boost::basic_regex<char,Traits> & expr,boost::system::error_code & ec)
```

AST · строки 465–471

```
470 Возвращает read_until(s, basic_streambuf_ref<Allocator>(b), expr, ec)
```

<a id="sym-1617593"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 476 · function

```
std::size_t boost::asio::read_until(SyncReadStream & s,boost::asio::basic_streambuf<Allocator> & b,MatchCondition match_condition,constraint_t<is_match_condition<MatchCondition>::value>)
```

AST · строки 476–481

```
480 Возвращает read_until(s, basic_streambuf_ref<Allocator>(b), match_condition)
```

<a id="sym-1617594"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 484 · function

```
std::size_t boost::asio::read_until(SyncReadStream & s,boost::asio::basic_streambuf<Allocator> & b,MatchCondition match_condition,boost::system::error_code & ec,constraint_t<is_match_condition<MatchCondition>::value>)
```

AST · строки 484–490

```
489 Возвращает read_until(s, basic_streambuf_ref<Allocator>(b), match_condition, ec)
```

<a id="sym-1617595"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 497 · function

```
std::size_t boost::asio::read_until(SyncReadStream & s,DynamicBuffer_v2 buffers,char delim,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>)
```

AST · строки 497–508

```
503 Объявляет — boost::system::error_code ec;
504 Объявляет — std::size_t bytes_transferred = read_until(s, static_cast<DynamicBuffer_v2&&>(buffers), delim, ec);
506 Вызывает boost::asio::detail::throw_error(ec, "read_until")
507 Возвращает bytes_transferred
```

<a id="sym-1617596"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 511 · function

```
std::size_t boost::asio::read_until(SyncReadStream & s,DynamicBuffer_v2 buffers,char delim,boost::system::error_code & ec,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>)
```

AST · строки 511–563

```
517 Объявляет — DynamicBuffer_v2& b = buffers;
519 Объявляет — std::size_t search_position = 0;
520 Цикл — for (;;)
523   Операция — typedef typename DynamicBuffer_v2::const_buffers_type buffers_type;
524   Операция — typedef buffers_iterator<buffers_type> iterator;
525   Объявляет — buffers_type data_buffers = const_cast<const DynamicBuffer_v2&>(b).data(0, b.size());
527   Объявляет — iterator begin = iterator::begin(data_buffers);
528   Объявляет — iterator start_pos = begin + search_position;
529   Объявляет — iterator end = iterator::end(data_buffers);
532   Объявляет — iterator iter = std::find(start_pos, end, delim);
533   Если (iter != end)
536     Записывает в ec значение boost::system::error_code()
537     Возвращает iter - begin + 1
539   Иначе
542     Записывает в search_position значение end - begin
546   Если (b.size() == b.max_size())
548     Записывает в ec значение error::not_found
549     Возвращает 0
553   Объявляет — std::size_t bytes_to_read = std::min<std::size_t>( std::max<std::size_t>(512, b.capacity() - b.size()), std::min<std::size_t>(65536, b.max_size() - b.size()));
556   Объявляет — std::size_t pos = b.size();
557   Вызывает b.grow(bytes_to_read)
558   Объявляет — std::size_t bytes_transferred = s.read_some(b.data(pos, bytes_to_read), ec);
559   Вызывает b.shrink(bytes_to_read - bytes_transferred)
560   Если (ec)
561     Возвращает 0
```

<a id="sym-1617597"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 566 · function

```
std::size_t boost::asio::read_until(SyncReadStream & s,DynamicBuffer_v2 buffers,BOOST_ASIO_STRING_VIEW_PARAM delim,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>)
```

AST · строки 566–577

```
572 Объявляет — boost::system::error_code ec;
573 Объявляет — std::size_t bytes_transferred = read_until(s, static_cast<DynamicBuffer_v2&&>(buffers), delim, ec);
575 Вызывает boost::asio::detail::throw_error(ec, "read_until")
576 Возвращает bytes_transferred
```

<a id="sym-1617598"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 580 · function

```
std::size_t boost::asio::read_until(SyncReadStream & s,DynamicBuffer_v2 buffers,BOOST_ASIO_STRING_VIEW_PARAM delim,boost::system::error_code & ec,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>)
```

AST · строки 580–641

```
586 Объявляет — DynamicBuffer_v2& b = buffers;
588 Объявляет — std::size_t search_position = 0;
589 Цикл — for (;;)
592   Операция — typedef typename DynamicBuffer_v2::const_buffers_type buffers_type;
593   Операция — typedef buffers_iterator<buffers_type> iterator;
594   Объявляет — buffers_type data_buffers = const_cast<const DynamicBuffer_v2&>(b).data(0, b.size());
596   Объявляет — iterator begin = iterator::begin(data_buffers);
597   Объявляет — iterator start_pos = begin + search_position;
598   Объявляет — iterator end = iterator::end(data_buffers);
601   Объявляет — std::pair<iterator, bool> result = detail::partial_search( start_pos, end, delim.begin(), delim.end());
603   Если (result.first != end)
605     Если (result.second)
608       Записывает в ec значение boost::system::error_code()
609       Возвращает result.first - begin + delim.length()
611     Иначе
614       Записывает в search_position значение result.first - begin
617   Иначе
620     Записывает в search_position значение end - begin
624   Если (b.size() == b.max_size())
626     Записывает в ec значение error::not_found
627     Возвращает 0
631   Объявляет — std::size_t bytes_to_read = std::min<std::size_t>( std::max<std::size_t>(512, b.capacity() - b.size()), std::min<std::size_t>(65536, b.max_size() - b.size()));
634   Объявляет — std::size_t pos = b.size();
635   Вызывает b.grow(bytes_to_read)
636   Объявляет — std::size_t bytes_transferred = s.read_some(b.data(pos, bytes_to_read), ec);
637   Вызывает b.shrink(bytes_to_read - bytes_transferred)
638   Если (ec)
639     Возвращает 0
```

<a id="sym-1617599"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 647 · function

```
std::size_t boost::asio::read_until(SyncReadStream & s,DynamicBuffer_v2 buffers,const boost::basic_regex<char,Traits> & expr,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>)
```

AST · строки 647–658

```
653 Объявляет — boost::system::error_code ec;
654 Объявляет — std::size_t bytes_transferred = read_until(s, static_cast<DynamicBuffer_v2&&>(buffers), expr, ec);
656 Вызывает boost::asio::detail::throw_error(ec, "read_until")
657 Возвращает bytes_transferred
```

<a id="sym-1617600"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 661 · function

```
std::size_t boost::asio::read_until(SyncReadStream & s,DynamicBuffer_v2 buffers,const boost::basic_regex<char,Traits> & expr,boost::system::error_code & ec,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>)
```

AST · строки 661–724

```
667 Объявляет — DynamicBuffer_v2& b = buffers;
669 Объявляет — std::size_t search_position = 0;
670 Цикл — for (;;)
673   Операция — typedef typename DynamicBuffer_v2::const_buffers_type buffers_type;
674   Операция — typedef buffers_iterator<buffers_type> iterator;
675   Объявляет — buffers_type data_buffers = const_cast<const DynamicBuffer_v2&>(b).data(0, b.size());
677   Объявляет — iterator begin = iterator::begin(data_buffers);
678   Объявляет — iterator start_pos = begin + search_position;
679   Объявляет — iterator end = iterator::end(data_buffers);
682   Объявляет — boost::match_results<iterator, typename std::vector<boost::sub_match<iterator>>::allocator_type> match_results;
685   Если (regex_search(start_pos, end, match_results, expr, detail::regex_match_flags()))
688     Если (match_results[0].matched)
691       Записывает в ec значение boost::system::error_code()
692       Возвращает match_results[0].second - begin
694     Иначе
697       Записывает в search_position значение match_results[0].first - begin
700   Иначе
703     Записывает в search_position значение end - begin
707   Если (b.size() == b.max_size())
709     Записывает в ec значение error::not_found
710     Возвращает 0
714   Объявляет — std::size_t bytes_to_read = std::min<std::size_t>( std::max<std::size_t>(512, b.capacity() - b.size()), std::min<std::size_t>(65536, b.max_size() - b.size()));
717   Объявляет — std::size_t pos = b.size();
718   Вызывает b.grow(bytes_to_read)
719   Объявляет — std::size_t bytes_transferred = s.read_some(b.data(pos, bytes_to_read), ec);
720   Вызывает b.shrink(bytes_to_read - bytes_transferred)
721   Если (ec)
722     Возвращает 0
```

<a id="sym-1617601"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 730 · function

```
std::size_t boost::asio::read_until(SyncReadStream & s,DynamicBuffer_v2 buffers,MatchCondition match_condition,constraint_t<is_match_condition<MatchCondition>::value>,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>)
```

AST · строки 730–745

```
739 Объявляет — boost::system::error_code ec;
740 Объявляет — std::size_t bytes_transferred = read_until(s, static_cast<DynamicBuffer_v2&&>(buffers), match_condition, ec);
743 Вызывает boost::asio::detail::throw_error(ec, "read_until")
744 Возвращает bytes_transferred
```

<a id="sym-1617602"></a>

## boost::asio::read_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 749 · function

```
std::size_t boost::asio::read_until(SyncReadStream & s,DynamicBuffer_v2 buffers,MatchCondition match_condition,boost::system::error_code & ec,constraint_t<is_match_condition<MatchCondition>::value>,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>)
```

AST · строки 749–809

```
758 Объявляет — DynamicBuffer_v2& b = buffers;
760 Объявляет — std::size_t search_position = 0;
761 Цикл — for (;;)
764   Операция — typedef typename DynamicBuffer_v2::const_buffers_type buffers_type;
765   Операция — typedef buffers_iterator<buffers_type> iterator;
766   Объявляет — buffers_type data_buffers = const_cast<const DynamicBuffer_v2&>(b).data(0, b.size());
768   Объявляет — iterator begin = iterator::begin(data_buffers);
769   Объявляет — iterator start_pos = begin + search_position;
770   Объявляет — iterator end = iterator::end(data_buffers);
773   Объявляет — std::pair<iterator, bool> result = match_condition(start_pos, end);
774   Если (result.second)
777     Записывает в ec значение boost::system::error_code()
778     Возвращает result.first - begin
780   Иначе
780     Если (result.first != end)
783       Записывает в search_position значение result.first - begin
785     Иначе
788       Записывает в search_position значение end - begin
792   Если (b.size() == b.max_size())
794     Записывает в ec значение error::not_found
795     Возвращает 0
799   Объявляет — std::size_t bytes_to_read = std::min<std::size_t>( std::max<std::size_t>(512, b.capacity() - b.size()), std::min<std::size_t>(65536, b.max_size() - b.size()));
802   Объявляет — std::size_t pos = b.size();
803   Вызывает b.grow(bytes_to_read)
804   Объявляет — std::size_t bytes_transferred = s.read_some(b.data(pos, bytes_to_read), ec);
805   Вызывает b.shrink(bytes_to_read - bytes_transferred)
806   Если (ec)
807     Возвращает 0
```

<a id="sym-1617603"></a>

## boost::asio::detail::read_until_delim_op_v1::read_until_delim_op_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 824 · function

```
boost::asio::detail::read_until_delim_op_v1::read_until_delim_op_v1(AsyncReadStream & stream,BufferSequence && buffers,char delim,ReadHandler & handler)
```

AST · строки 824–836

```
827 Инициализирует — : base_from_cancellation_state<ReadHandler>( handler, enable_partial_cancellation()), stream_(stream), buffers_(static_cast<BufferSequence&&>(buffers)), delim_(delim), start_(0), search_position_(0), handler_(static_cast<ReadHandler&&>(handler))
835 Пустое тело функции.
```

<a id="sym-1617604"></a>

## boost::asio::detail::read_until_delim_op_v1::read_until_delim_op_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 838 · function

```
boost::asio::detail::read_until_delim_op_v1::read_until_delim_op_v1(const read_until_delim_op_v1 & other)
```

AST · строки 838–847

```
839 Инициализирует — : base_from_cancellation_state<ReadHandler>(other), stream_(other.stream_), buffers_(other.buffers_), delim_(other.delim_), start_(other.start_), search_position_(other.search_position_), handler_(other.handler_)
846 Пустое тело функции.
```

<a id="sym-1617605"></a>

## boost::asio::detail::read_until_delim_op_v1::read_until_delim_op_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 849 · function

```
boost::asio::detail::read_until_delim_op_v1::read_until_delim_op_v1(read_until_delim_op_v1 && other)
```

AST · строки 849–859

```
850 Инициализирует — : base_from_cancellation_state<ReadHandler>( static_cast<base_from_cancellation_state<ReadHandler>&&>(other)), stream_(other.stream_), buffers_(static_cast<DynamicBuffer_v1&&>(other.buffers_)), delim_(other.delim_), start_(other.start_), search_position_(other.search_position_), handler_(static_cast<ReadHandler&&>(other.handler_))
858 Пустое тело функции.
```

<a id="sym-1617606"></a>

## boost::asio::detail::read_until_delim_op_v1::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 861 · function

```
void boost::asio::detail::read_until_delim_op_v1::operator ()(boost::system::error_code ec,std::size_t bytes_transferred,int start=0)
```

AST · строки 861–942

```
864 Объявляет — const std::size_t not_found = (std::numeric_limits<std::size_t>::max)();
865 Объявляет — std::size_t bytes_to_read;
866 Выбор ветви — switch (start_ = start)
868   Ветка 1
869     Цикл — for (;;)
873       Операция — typedef typename DynamicBuffer_v1::const_buffers_type buffers_type;
875       Операция — typedef buffers_iterator<buffers_type> iterator;
876       Объявляет — buffers_type data_buffers = buffers_.data();
877       Объявляет — iterator begin = iterator::begin(data_buffers);
878       Объявляет — iterator start_pos = begin + search_position_;
879       Объявляет — iterator end = iterator::end(data_buffers);
882       Объявляет — iterator iter = std::find(start_pos, end, delim_);
883       Если (iter != end)
886         Записывает в search_position_ значение iter - begin + 1
887         Записывает в bytes_to_read значение 0
891       Иначе
891         Если (buffers_.size() == buffers_.max_size())
893           Записывает в search_position_ значение not_found
894           Записывает в bytes_to_read значение 0
898         Иначе
901           Записывает в search_position_ значение end - begin
902           Записывает в bytes_to_read значение std::min<std::size_t>( std::max<std::size_t>(512, buffers_.capacity() - buffers_.size()), std::min<std::size_t>(65536, buffers_.max_size() - buffers_.size()))
911       Если (!start && bytes_to_read == 0)
912         Выходит из ближайшего цикла или switch — break;
916       Вызывает BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "async_read_until"))
918       Вызывает stream_.async_read_some(buffers_.prepare(bytes_to_read), static_cast<read_until_delim_op_v1&&>(*this))
921       Завершает вызов без значения
921       Ветка default
922         Вызывает buffers_.commit(bytes_transferred)
923         Если (ec || bytes_transferred == 0)
924           Выходит из ближайшего цикла или switch — break;
925         Если (this->cancelled() != cancellation_type::none)
927           Записывает в ec значение error::operation_aborted
928           Выходит из ближайшего цикла или switch — break;
932     Объявляет — const boost::system::error_code result_ec = (search_position_ == not_found) ? error::not_found : ec;
936     Объявляет — const std::size_t result_n = (ec || search_position_ == not_found) ? 0 : search_position_;
940     Вызывает static_cast<ReadHandler&&>(handler_)(result_ec, result_n)
```

<a id="sym-1617607"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 955 · function

```
bool boost::asio::detail::asio_handler_is_continuation(read_until_delim_op_v1<AsyncReadStream,DynamicBuffer_v1,ReadHandler> * this_handler)
```

AST · строки 955–962

```
959 Возвращает this_handler->start_ == 0 ? true : boost_asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-1617608"></a>

## boost::asio::detail::initiate_async_read_until_delim_v1::initiate_async_read_until_delim_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 970 · function

```
boost::asio::detail::initiate_async_read_until_delim_v1::initiate_async_read_until_delim_v1(AsyncReadStream & stream)
```

AST · строки 970–973

```
971 Инициализирует — : stream_(stream)
972 Пустое тело функции.
```

<a id="sym-1617609"></a>

## boost::asio::detail::initiate_async_read_until_delim_v1::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 975 · function

```
executor_type boost::asio::detail::initiate_async_read_until_delim_v1::get_executor() const
```

Возвращает результат stream_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 975–978

```
977 Возвращает stream_.get_executor()
```

<a id="sym-1617610"></a>

## boost::asio::detail::initiate_async_read_until_delim_v1::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 981 · function

```
void boost::asio::detail::initiate_async_read_until_delim_v1::operator ()(ReadHandler && handler,DynamicBuffer_v1 && buffers,char delim) const
```

AST с фрагментами · строки 981–995

```
987 Вызывает BOOST_ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
987 Операция — type_check
989 Объявляет — non_const_lvalue<ReadHandler> handler2(handler);
990 Вызывает read_until_delim_op_v1<AsyncReadStream, decay_t<DynamicBuffer_v1>, decay_t<ReadHandler>>( stream_, static_cast<DynamicBuffer_v1&&>(buffers), delim, handler2.value)(boost::system::error_code(), 0, 1)
```

<a id="sym-1617611"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1013 · function

```
Associator<ReadHandler,DefaultCandidate>::type boost::asio::associator::get(const detail::read_until_delim_op_v1<AsyncReadStream,DynamicBuffer_v1,ReadHandler> & h)
```

AST · строки 1013–1018

```
1017 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1617612"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1020 · function

```
auto boost::asio::associator::get(const detail::read_until_delim_op_v1<AsyncReadStream,DynamicBuffer_v1,ReadHandler> & h,const DefaultCandidate & c)
```

AST · строки 1020–1027

```
1026 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1617613"></a>

## boost::asio::detail::read_until_delim_string_op_v1::read_until_delim_string_op_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1041 · function

```
boost::asio::detail::read_until_delim_string_op_v1::read_until_delim_string_op_v1(AsyncReadStream & stream,BufferSequence && buffers,const std::string & delim,ReadHandler & handler)
```

AST · строки 1041–1053

```
1044 Инициализирует — : base_from_cancellation_state<ReadHandler>( handler, enable_partial_cancellation()), stream_(stream), buffers_(static_cast<BufferSequence&&>(buffers)), delim_(delim), start_(0), search_position_(0), handler_(static_cast<ReadHandler&&>(handler))
1052 Пустое тело функции.
```

<a id="sym-1617614"></a>

## boost::asio::detail::read_until_delim_string_op_v1::read_until_delim_string_op_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1055 · function

```
boost::asio::detail::read_until_delim_string_op_v1::read_until_delim_string_op_v1(const read_until_delim_string_op_v1 & other)
```

AST · строки 1055–1064

```
1056 Инициализирует — : base_from_cancellation_state<ReadHandler>(other), stream_(other.stream_), buffers_(other.buffers_), delim_(other.delim_), start_(other.start_), search_position_(other.search_position_), handler_(other.handler_)
1063 Пустое тело функции.
```

<a id="sym-1617615"></a>

## boost::asio::detail::read_until_delim_string_op_v1::read_until_delim_string_op_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1066 · function

```
boost::asio::detail::read_until_delim_string_op_v1::read_until_delim_string_op_v1(read_until_delim_string_op_v1 && other)
```

AST · строки 1066–1076

```
1067 Инициализирует — : base_from_cancellation_state<ReadHandler>( static_cast<base_from_cancellation_state<ReadHandler>&&>(other)), stream_(other.stream_), buffers_(static_cast<DynamicBuffer_v1&&>(other.buffers_)), delim_(static_cast<std::string&&>(other.delim_)), start_(other.start_), search_position_(other.search_position_), handler_(static_cast<ReadHandler&&>(other.handler_))
1075 Пустое тело функции.
```

<a id="sym-1617616"></a>

## boost::asio::detail::read_until_delim_string_op_v1::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1078 · function

```
void boost::asio::detail::read_until_delim_string_op_v1::operator ()(boost::system::error_code ec,std::size_t bytes_transferred,int start=0)
```

AST · строки 1078–1170

```
1081 Объявляет — const std::size_t not_found = (std::numeric_limits<std::size_t>::max)();
1082 Объявляет — std::size_t bytes_to_read;
1083 Выбор ветви — switch (start_ = start)
1085   Ветка 1
1086     Цикл — for (;;)
1090       Операция — typedef typename DynamicBuffer_v1::const_buffers_type buffers_type;
1092       Операция — typedef buffers_iterator<buffers_type> iterator;
1093       Объявляет — buffers_type data_buffers = buffers_.data();
1094       Объявляет — iterator begin = iterator::begin(data_buffers);
1095       Объявляет — iterator start_pos = begin + search_position_;
1096       Объявляет — iterator end = iterator::end(data_buffers);
1099       Объявляет — std::pair<iterator, bool> result = detail::partial_search( start_pos, end, delim_.begin(), delim_.end());
1101       Если (result.first != end && result.second)
1104         Записывает в search_position_ значение result.first - begin + delim_.length()
1105         Записывает в bytes_to_read значение 0
1109       Иначе
1109         Если (buffers_.size() == buffers_.max_size())
1111           Записывает в search_position_ значение not_found
1112           Записывает в bytes_to_read значение 0
1116         Иначе
1118           Если (result.first != end)
1122             Записывает в search_position_ значение result.first - begin
1124           Иначе
1127             Записывает в search_position_ значение end - begin
1130           Записывает в bytes_to_read значение std::min<std::size_t>( std::max<std::size_t>(512, buffers_.capacity() - buffers_.size()), std::min<std::size_t>(65536, buffers_.max_size() - buffers_.size()))
1139       Если (!start && bytes_to_read == 0)
1140         Выходит из ближайшего цикла или switch — break;
1144       Вызывает BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "async_read_until"))
1146       Вызывает stream_.async_read_some(buffers_.prepare(bytes_to_read), static_cast<read_until_delim_string_op_v1&&>(*this))
1149       Завершает вызов без значения
1149       Ветка default
1150         Вызывает buffers_.commit(bytes_transferred)
1151         Если (ec || bytes_transferred == 0)
1152           Выходит из ближайшего цикла или switch — break;
1153         Если (this->cancelled() != cancellation_type::none)
1155           Записывает в ec значение error::operation_aborted
1156           Выходит из ближайшего цикла или switch — break;
1160     Объявляет — const boost::system::error_code result_ec = (search_position_ == not_found) ? error::not_found : ec;
1164     Объявляет — const std::size_t result_n = (ec || search_position_ == not_found) ? 0 : search_position_;
1168     Вызывает static_cast<ReadHandler&&>(handler_)(result_ec, result_n)
```

<a id="sym-1617617"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1183 · function

```
bool boost::asio::detail::asio_handler_is_continuation(read_until_delim_string_op_v1<AsyncReadStream,DynamicBuffer_v1,ReadHandler> * this_handler)
```

AST · строки 1183–1190

```
1187 Возвращает this_handler->start_ == 0 ? true : boost_asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-1617618"></a>

## boost::asio::detail::initiate_async_read_until_delim_string_v1::initiate_async_read_until_delim_string_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1198 · function

```
boost::asio::detail::initiate_async_read_until_delim_string_v1::initiate_async_read_until_delim_string_v1(AsyncReadStream & stream)
```

AST · строки 1198–1201

```
1199 Инициализирует — : stream_(stream)
1200 Пустое тело функции.
```

<a id="sym-1617619"></a>

## boost::asio::detail::initiate_async_read_until_delim_string_v1::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1203 · function

```
executor_type boost::asio::detail::initiate_async_read_until_delim_string_v1::get_executor() const
```

Возвращает результат stream_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1203–1206

```
1205 Возвращает stream_.get_executor()
```

<a id="sym-1617620"></a>

## boost::asio::detail::initiate_async_read_until_delim_string_v1::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1209 · function

```
void boost::asio::detail::initiate_async_read_until_delim_string_v1::operator ()(ReadHandler && handler,DynamicBuffer_v1 && buffers,const std::string & delim) const
```

AST с фрагментами · строки 1209–1223

```
1215 Вызывает BOOST_ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
1215 Операция — type_check
1217 Объявляет — non_const_lvalue<ReadHandler> handler2(handler);
1218 Вызывает read_until_delim_string_op_v1<AsyncReadStream, decay_t<DynamicBuffer_v1>, decay_t<ReadHandler>>( stream_, static_cast<DynamicBuffer_v1&&>(buffers), delim, handler2.value)(boost::system::error_code(), 0, 1)
```

<a id="sym-1617621"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1241 · function

```
Associator<ReadHandler,DefaultCandidate>::type boost::asio::associator::get(const detail::read_until_delim_string_op_v1<AsyncReadStream,DynamicBuffer_v1,ReadHandler> & h)
```

AST · строки 1241–1246

```
1245 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1617622"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1248 · function

```
auto boost::asio::associator::get(const detail::read_until_delim_string_op_v1<AsyncReadStream,DynamicBuffer_v1,ReadHandler> & h,const DefaultCandidate & c)
```

AST · строки 1248–1255

```
1254 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1617623"></a>

## boost::asio::detail::read_until_expr_op_v1::read_until_expr_op_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1272 · function

```
boost::asio::detail::read_until_expr_op_v1::read_until_expr_op_v1(AsyncReadStream & stream,BufferSequence && buffers,const boost::basic_regex<char,Traits> & expr,ReadHandler & handler)
```

AST · строки 1272–1283

```
1274 Инициализирует — : base_from_cancellation_state<ReadHandler>( handler, enable_partial_cancellation()), stream_(stream), buffers_(static_cast<BufferSequence&&>(buffers)), expr_(expr), start_(0), search_position_(0), handler_(static_cast<ReadHandler&&>(handler))
1282 Пустое тело функции.
```

<a id="sym-1617624"></a>

## boost::asio::detail::read_until_expr_op_v1::read_until_expr_op_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1285 · function

```
boost::asio::detail::read_until_expr_op_v1::read_until_expr_op_v1(const read_until_expr_op_v1 & other)
```

AST · строки 1285–1294

```
1286 Инициализирует — : base_from_cancellation_state<ReadHandler>(other), stream_(other.stream_), buffers_(other.buffers_), expr_(other.expr_), start_(other.start_), search_position_(other.search_position_), handler_(other.handler_)
1293 Пустое тело функции.
```

<a id="sym-1617625"></a>

## boost::asio::detail::read_until_expr_op_v1::read_until_expr_op_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1296 · function

```
boost::asio::detail::read_until_expr_op_v1::read_until_expr_op_v1(read_until_expr_op_v1 && other)
```

AST · строки 1296–1306

```
1297 Инициализирует — : base_from_cancellation_state<ReadHandler>( static_cast<base_from_cancellation_state<ReadHandler>&&>(other)), stream_(other.stream_), buffers_(static_cast<DynamicBuffer_v1&&>(other.buffers_)), expr_(other.expr_), start_(other.start_), search_position_(other.search_position_), handler_(static_cast<ReadHandler&&>(other.handler_))
1305 Пустое тело функции.
```

<a id="sym-1617626"></a>

## boost::asio::detail::read_until_expr_op_v1::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1308 · function

```
void boost::asio::detail::read_until_expr_op_v1::operator ()(boost::system::error_code ec,std::size_t bytes_transferred,int start=0)
```

AST · строки 1308–1403

```
1311 Объявляет — const std::size_t not_found = (std::numeric_limits<std::size_t>::max)();
1312 Объявляет — std::size_t bytes_to_read;
1313 Выбор ветви — switch (start_ = start)
1315   Ветка 1
1316     Цикл — for (;;)
1320       Операция — typedef typename DynamicBuffer_v1::const_buffers_type buffers_type;
1322       Операция — typedef buffers_iterator<buffers_type> iterator;
1323       Объявляет — buffers_type data_buffers = buffers_.data();
1324       Объявляет — iterator begin = iterator::begin(data_buffers);
1325       Объявляет — iterator start_pos = begin + search_position_;
1326       Объявляет — iterator end = iterator::end(data_buffers);
1329       Объявляет — boost::match_results<iterator, typename std::vector<boost::sub_match<iterator>>::allocator_type> match_results;
1332       Объявляет — bool match = regex_search(start_pos, end, match_results, expr_, regex_match_flags());
1334       Если (match && match_results[0].matched)
1337         Записывает в search_position_ значение match_results[0].second - begin
1338         Записывает в bytes_to_read значение 0
1342       Иначе
1342         Если (buffers_.size() == buffers_.max_size())
1344           Записывает в search_position_ значение not_found
1345           Записывает в bytes_to_read значение 0
1349         Иначе
1351           Если (match)
1355             Записывает в search_position_ значение match_results[0].first - begin
1357           Иначе
1360             Записывает в search_position_ значение end - begin
1363           Записывает в bytes_to_read значение std::min<std::size_t>( std::max<std::size_t>(512, buffers_.capacity() - buffers_.size()), std::min<std::size_t>(65536, buffers_.max_size() - buffers_.size()))
1372       Если (!start && bytes_to_read == 0)
1373         Выходит из ближайшего цикла или switch — break;
1377       Вызывает BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "async_read_until"))
1379       Вызывает stream_.async_read_some(buffers_.prepare(bytes_to_read), static_cast<read_until_expr_op_v1&&>(*this))
1382       Завершает вызов без значения
1382       Ветка default
1383         Вызывает buffers_.commit(bytes_transferred)
1384         Если (ec || bytes_transferred == 0)
1385           Выходит из ближайшего цикла или switch — break;
1386         Если (this->cancelled() != cancellation_type::none)
1388           Записывает в ec значение error::operation_aborted
1389           Выходит из ближайшего цикла или switch — break;
1393     Объявляет — const boost::system::error_code result_ec = (search_position_ == not_found) ? error::not_found : ec;
1397     Объявляет — const std::size_t result_n = (ec || search_position_ == not_found) ? 0 : search_position_;
1401     Вызывает static_cast<ReadHandler&&>(handler_)(result_ec, result_n)
```

<a id="sym-1617627"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1416 · function

```
bool boost::asio::detail::asio_handler_is_continuation(read_until_expr_op_v1<AsyncReadStream,DynamicBuffer_v1,RegEx,ReadHandler> * this_handler)
```

AST · строки 1416–1423

```
1420 Возвращает this_handler->start_ == 0 ? true : boost_asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-1617628"></a>

## boost::asio::detail::initiate_async_read_until_expr_v1::initiate_async_read_until_expr_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1431 · function

```
boost::asio::detail::initiate_async_read_until_expr_v1::initiate_async_read_until_expr_v1(AsyncReadStream & stream)
```

AST · строки 1431–1434

```
1432 Инициализирует — : stream_(stream)
1433 Пустое тело функции.
```

<a id="sym-1617629"></a>

## boost::asio::detail::initiate_async_read_until_expr_v1::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1436 · function

```
executor_type boost::asio::detail::initiate_async_read_until_expr_v1::get_executor() const
```

Возвращает результат stream_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1436–1439

```
1438 Возвращает stream_.get_executor()
```

<a id="sym-1617630"></a>

## boost::asio::detail::initiate_async_read_until_expr_v1::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1442 · function

```
void boost::asio::detail::initiate_async_read_until_expr_v1::operator ()(ReadHandler && handler,DynamicBuffer_v1 && buffers,const RegEx & expr) const
```

AST с фрагментами · строки 1442–1455

```
1447 Вызывает BOOST_ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
1447 Операция — type_check
1449 Объявляет — non_const_lvalue<ReadHandler> handler2(handler);
1450 Вызывает read_until_expr_op_v1<AsyncReadStream, decay_t<DynamicBuffer_v1>, RegEx, decay_t<ReadHandler>>( stream_, static_cast<DynamicBuffer_v1&&>(buffers), expr, handler2.value)(boost::system::error_code(), 0, 1)
```

<a id="sym-1617631"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1473 · function

```
Associator<ReadHandler,DefaultCandidate>::type boost::asio::associator::get(const detail::read_until_expr_op_v1<AsyncReadStream,DynamicBuffer_v1,RegEx,ReadHandler> & h)
```

AST · строки 1473–1478

```
1477 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1617632"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1480 · function

```
auto boost::asio::associator::get(const detail::read_until_expr_op_v1<AsyncReadStream,DynamicBuffer_v1,RegEx,ReadHandler> & h,const DefaultCandidate & c)
```

AST · строки 1480–1487

```
1486 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1617633"></a>

## boost::asio::detail::read_until_match_op_v1::read_until_match_op_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1503 · function

```
boost::asio::detail::read_until_match_op_v1::read_until_match_op_v1(AsyncReadStream & stream,BufferSequence && buffers,MatchCondition match_condition,ReadHandler & handler)
```

AST · строки 1503–1515

```
1506 Инициализирует — : base_from_cancellation_state<ReadHandler>( handler, enable_partial_cancellation()), stream_(stream), buffers_(static_cast<BufferSequence&&>(buffers)), match_condition_(match_condition), start_(0), search_position_(0), handler_(static_cast<ReadHandler&&>(handler))
1514 Пустое тело функции.
```

<a id="sym-1617634"></a>

## boost::asio::detail::read_until_match_op_v1::read_until_match_op_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1517 · function

```
boost::asio::detail::read_until_match_op_v1::read_until_match_op_v1(const read_until_match_op_v1 & other)
```

AST · строки 1517–1526

```
1518 Инициализирует — : base_from_cancellation_state<ReadHandler>(other), stream_(other.stream_), buffers_(other.buffers_), match_condition_(other.match_condition_), start_(other.start_), search_position_(other.search_position_), handler_(other.handler_)
1525 Пустое тело функции.
```

<a id="sym-1617635"></a>

## boost::asio::detail::read_until_match_op_v1::read_until_match_op_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1528 · function

```
boost::asio::detail::read_until_match_op_v1::read_until_match_op_v1(read_until_match_op_v1 && other)
```

AST · строки 1528–1538

```
1529 Инициализирует — : base_from_cancellation_state<ReadHandler>( static_cast<base_from_cancellation_state<ReadHandler>&&>(other)), stream_(other.stream_), buffers_(static_cast<DynamicBuffer_v1&&>(other.buffers_)), match_condition_(other.match_condition_), start_(other.start_), search_position_(other.search_position_), handler_(static_cast<ReadHandler&&>(other.handler_))
1537 Пустое тело функции.
```

<a id="sym-1617636"></a>

## boost::asio::detail::read_until_match_op_v1::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1540 · function

```
void boost::asio::detail::read_until_match_op_v1::operator ()(boost::system::error_code ec,std::size_t bytes_transferred,int start=0)
```

AST · строки 1540–1631

```
1543 Объявляет — const std::size_t not_found = (std::numeric_limits<std::size_t>::max)();
1544 Объявляет — std::size_t bytes_to_read;
1545 Выбор ветви — switch (start_ = start)
1547   Ветка 1
1548     Цикл — for (;;)
1552       Операция — typedef typename DynamicBuffer_v1::const_buffers_type buffers_type;
1554       Операция — typedef buffers_iterator<buffers_type> iterator;
1555       Объявляет — buffers_type data_buffers = buffers_.data();
1556       Объявляет — iterator begin = iterator::begin(data_buffers);
1557       Объявляет — iterator start_pos = begin + search_position_;
1558       Объявляет — iterator end = iterator::end(data_buffers);
1561       Объявляет — std::pair<iterator, bool> result = match_condition_(start_pos, end);
1562       Если (result.second)
1565         Записывает в search_position_ значение result.first - begin
1566         Записывает в bytes_to_read значение 0
1570       Иначе
1570         Если (buffers_.size() == buffers_.max_size())
1572           Записывает в search_position_ значение not_found
1573           Записывает в bytes_to_read значение 0
1577         Иначе
1579           Если (result.first != end)
1583             Записывает в search_position_ значение result.first - begin
1585           Иначе
1588             Записывает в search_position_ значение end - begin
1591           Записывает в bytes_to_read значение std::min<std::size_t>( std::max<std::size_t>(512, buffers_.capacity() - buffers_.size()), std::min<std::size_t>(65536, buffers_.max_size() - buffers_.size()))
1600       Если (!start && bytes_to_read == 0)
1601         Выходит из ближайшего цикла или switch — break;
1605       Вызывает BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "async_read_until"))
1607       Вызывает stream_.async_read_some(buffers_.prepare(bytes_to_read), static_cast<read_until_match_op_v1&&>(*this))
1610       Завершает вызов без значения
1610       Ветка default
1611         Вызывает buffers_.commit(bytes_transferred)
1612         Если (ec || bytes_transferred == 0)
1613           Выходит из ближайшего цикла или switch — break;
1614         Если (this->cancelled() != cancellation_type::none)
1616           Записывает в ec значение error::operation_aborted
1617           Выходит из ближайшего цикла или switch — break;
1621     Объявляет — const boost::system::error_code result_ec = (search_position_ == not_found) ? error::not_found : ec;
1625     Объявляет — const std::size_t result_n = (ec || search_position_ == not_found) ? 0 : search_position_;
1629     Вызывает static_cast<ReadHandler&&>(handler_)(result_ec, result_n)
```

<a id="sym-1617637"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1644 · function

```
bool boost::asio::detail::asio_handler_is_continuation(read_until_match_op_v1<AsyncReadStream,DynamicBuffer_v1,MatchCondition,ReadHandler> * this_handler)
```

AST · строки 1644–1651

```
1648 Возвращает this_handler->start_ == 0 ? true : boost_asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-1617638"></a>

## boost::asio::detail::initiate_async_read_until_match_v1::initiate_async_read_until_match_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1659 · function

```
boost::asio::detail::initiate_async_read_until_match_v1::initiate_async_read_until_match_v1(AsyncReadStream & stream)
```

AST · строки 1659–1662

```
1660 Инициализирует — : stream_(stream)
1661 Пустое тело функции.
```

<a id="sym-1617639"></a>

## boost::asio::detail::initiate_async_read_until_match_v1::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1664 · function

```
executor_type boost::asio::detail::initiate_async_read_until_match_v1::get_executor() const
```

Возвращает результат stream_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1664–1667

```
1666 Возвращает stream_.get_executor()
```

<a id="sym-1617640"></a>

## boost::asio::detail::initiate_async_read_until_match_v1::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1671 · function

```
void boost::asio::detail::initiate_async_read_until_match_v1::operator ()(ReadHandler && handler,DynamicBuffer_v1 && buffers,MatchCondition match_condition) const
```

AST с фрагментами · строки 1671–1685

```
1677 Вызывает BOOST_ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
1677 Операция — type_check
1679 Объявляет — non_const_lvalue<ReadHandler> handler2(handler);
1680 Вызывает read_until_match_op_v1<AsyncReadStream, decay_t<DynamicBuffer_v1>, MatchCondition, decay_t<ReadHandler>>( stream_, static_cast<DynamicBuffer_v1&&>(buffers), match_condition, handler2.value)(boost::system::error_code(), 0, 1)
```

<a id="sym-1617641"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1703 · function

```
Associator<ReadHandler,DefaultCandidate>::type boost::asio::associator::get(const detail::read_until_match_op_v1<AsyncReadStream,DynamicBuffer_v1,MatchCondition,ReadHandler> & h)
```

AST · строки 1703–1708

```
1707 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1617642"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1710 · function

```
auto boost::asio::associator::get(const detail::read_until_match_op_v1<AsyncReadStream,DynamicBuffer_v1,MatchCondition,ReadHandler> & h,const DefaultCandidate & c)
```

AST · строки 1710–1717

```
1716 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1617643"></a>

## boost::asio::detail::read_until_delim_op_v2::read_until_delim_op_v2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1734 · function

```
boost::asio::detail::read_until_delim_op_v2::read_until_delim_op_v2(AsyncReadStream & stream,BufferSequence && buffers,char delim,ReadHandler & handler)
```

AST · строки 1734–1747

```
1737 Инициализирует — : base_from_cancellation_state<ReadHandler>( handler, enable_partial_cancellation()), stream_(stream), buffers_(static_cast<BufferSequence&&>(buffers)), delim_(delim), start_(0), search_position_(0), bytes_to_read_(0), handler_(static_cast<ReadHandler&&>(handler))
1746 Пустое тело функции.
```

<a id="sym-1617644"></a>

## boost::asio::detail::read_until_delim_op_v2::read_until_delim_op_v2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1749 · function

```
boost::asio::detail::read_until_delim_op_v2::read_until_delim_op_v2(const read_until_delim_op_v2 & other)
```

AST · строки 1749–1759

```
1750 Инициализирует — : base_from_cancellation_state<ReadHandler>(other), stream_(other.stream_), buffers_(other.buffers_), delim_(other.delim_), start_(other.start_), search_position_(other.search_position_), bytes_to_read_(other.bytes_to_read_), handler_(other.handler_)
1758 Пустое тело функции.
```

<a id="sym-1617645"></a>

## boost::asio::detail::read_until_delim_op_v2::read_until_delim_op_v2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1761 · function

```
boost::asio::detail::read_until_delim_op_v2::read_until_delim_op_v2(read_until_delim_op_v2 && other)
```

AST · строки 1761–1772

```
1762 Инициализирует — : base_from_cancellation_state<ReadHandler>( static_cast<base_from_cancellation_state<ReadHandler>&&>(other)), stream_(other.stream_), buffers_(static_cast<DynamicBuffer_v2&&>(other.buffers_)), delim_(other.delim_), start_(other.start_), search_position_(other.search_position_), bytes_to_read_(other.bytes_to_read_), handler_(static_cast<ReadHandler&&>(other.handler_))
1771 Пустое тело функции.
```

<a id="sym-1617646"></a>

## boost::asio::detail::read_until_delim_op_v2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1774 · function

```
void boost::asio::detail::read_until_delim_op_v2::operator ()(boost::system::error_code ec,std::size_t bytes_transferred,int start=0)
```

AST · строки 1774–1859

```
1777 Объявляет — const std::size_t not_found = (std::numeric_limits<std::size_t>::max)();
1778 Объявляет — std::size_t pos;
1779 Выбор ветви — switch (start_ = start)
1781   Ветка 1
1782     Цикл — for (;;)
1786       Операция — typedef typename DynamicBuffer_v2::const_buffers_type buffers_type;
1788       Операция — typedef buffers_iterator<buffers_type> iterator;
1789       Объявляет — buffers_type data_buffers = const_cast<const DynamicBuffer_v2&>(buffers_).data( 0, buffers_.size());
1792       Объявляет — iterator begin = iterator::begin(data_buffers);
1793       Объявляет — iterator start_pos = begin + search_position_;
1794       Объявляет — iterator end = iterator::end(data_buffers);
1797       Объявляет — iterator iter = std::find(start_pos, end, delim_);
1798       Если (iter != end)
1801         Записывает в search_position_ значение iter - begin + 1
1802         Записывает в bytes_to_read_ значение 0
1806       Иначе
1806         Если (buffers_.size() == buffers_.max_size())
1808           Записывает в search_position_ значение not_found
1809           Записывает в bytes_to_read_ значение 0
1813         Иначе
1816           Записывает в search_position_ значение end - begin
1817           Записывает в bytes_to_read_ значение std::min<std::size_t>( std::max<std::size_t>(512, buffers_.capacity() - buffers_.size()), std::min<std::size_t>(65536, buffers_.max_size() - buffers_.size()))
1826       Если (!start && bytes_to_read_ == 0)
1827         Выходит из ближайшего цикла или switch — break;
1830       Записывает в pos значение buffers_.size()
1831       Вызывает buffers_.grow(bytes_to_read_)
1833       Вызывает BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "async_read_until"))
1835       Вызывает stream_.async_read_some(buffers_.data(pos, bytes_to_read_), static_cast<read_until_delim_op_v2&&>(*this))
1838       Завершает вызов без значения
1838       Ветка default
1839         Вызывает buffers_.shrink(bytes_to_read_ - bytes_transferred)
1840         Если (ec || bytes_transferred == 0)
1841           Выходит из ближайшего цикла или switch — break;
1842         Если (this->cancelled() != cancellation_type::none)
1844           Записывает в ec значение error::operation_aborted
1845           Выходит из ближайшего цикла или switch — break;
1849     Объявляет — const boost::system::error_code result_ec = (search_position_ == not_found) ? error::not_found : ec;
1853     Объявляет — const std::size_t result_n = (ec || search_position_ == not_found) ? 0 : search_position_;
1857     Вызывает static_cast<ReadHandler&&>(handler_)(result_ec, result_n)
```

<a id="sym-1617647"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1873 · function

```
bool boost::asio::detail::asio_handler_is_continuation(read_until_delim_op_v2<AsyncReadStream,DynamicBuffer_v2,ReadHandler> * this_handler)
```

AST · строки 1873–1880

```
1877 Возвращает this_handler->start_ == 0 ? true : boost_asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-1617648"></a>

## boost::asio::detail::initiate_async_read_until_delim_v2::initiate_async_read_until_delim_v2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1888 · function

```
boost::asio::detail::initiate_async_read_until_delim_v2::initiate_async_read_until_delim_v2(AsyncReadStream & stream)
```

AST · строки 1888–1891

```
1889 Инициализирует — : stream_(stream)
1890 Пустое тело функции.
```

<a id="sym-1617649"></a>

## boost::asio::detail::initiate_async_read_until_delim_v2::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1893 · function

```
executor_type boost::asio::detail::initiate_async_read_until_delim_v2::get_executor() const
```

Возвращает результат stream_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1893–1896

```
1895 Возвращает stream_.get_executor()
```

<a id="sym-1617650"></a>

## boost::asio::detail::initiate_async_read_until_delim_v2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1899 · function

```
void boost::asio::detail::initiate_async_read_until_delim_v2::operator ()(ReadHandler && handler,DynamicBuffer_v2 && buffers,char delim) const
```

AST с фрагментами · строки 1899–1912

```
1904 Вызывает BOOST_ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
1904 Операция — type_check
1906 Объявляет — non_const_lvalue<ReadHandler> handler2(handler);
1907 Вызывает read_until_delim_op_v2<AsyncReadStream, decay_t<DynamicBuffer_v2>, decay_t<ReadHandler>>( stream_, static_cast<DynamicBuffer_v2&&>(buffers), delim, handler2.value)(boost::system::error_code(), 0, 1)
```

<a id="sym-1617651"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1930 · function

```
Associator<ReadHandler,DefaultCandidate>::type boost::asio::associator::get(const detail::read_until_delim_op_v2<AsyncReadStream,DynamicBuffer_v2,ReadHandler> & h)
```

AST · строки 1930–1935

```
1934 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1617652"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1937 · function

```
auto boost::asio::associator::get(const detail::read_until_delim_op_v2<AsyncReadStream,DynamicBuffer_v2,ReadHandler> & h,const DefaultCandidate & c)
```

AST · строки 1937–1944

```
1943 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1617653"></a>

## boost::asio::detail::read_until_delim_string_op_v2::read_until_delim_string_op_v2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1958 · function

```
boost::asio::detail::read_until_delim_string_op_v2::read_until_delim_string_op_v2(AsyncReadStream & stream,BufferSequence && buffers,const std::string & delim,ReadHandler & handler)
```

AST · строки 1958–1971

```
1961 Инициализирует — : base_from_cancellation_state<ReadHandler>( handler, enable_partial_cancellation()), stream_(stream), buffers_(static_cast<BufferSequence&&>(buffers)), delim_(delim), start_(0), search_position_(0), bytes_to_read_(0), handler_(static_cast<ReadHandler&&>(handler))
1970 Пустое тело функции.
```

<a id="sym-1617654"></a>

## boost::asio::detail::read_until_delim_string_op_v2::read_until_delim_string_op_v2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1973 · function

```
boost::asio::detail::read_until_delim_string_op_v2::read_until_delim_string_op_v2(const read_until_delim_string_op_v2 & other)
```

AST · строки 1973–1983

```
1974 Инициализирует — : base_from_cancellation_state<ReadHandler>(other), stream_(other.stream_), buffers_(other.buffers_), delim_(other.delim_), start_(other.start_), search_position_(other.search_position_), bytes_to_read_(other.bytes_to_read_), handler_(other.handler_)
1982 Пустое тело функции.
```

<a id="sym-1617655"></a>

## boost::asio::detail::read_until_delim_string_op_v2::read_until_delim_string_op_v2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1985 · function

```
boost::asio::detail::read_until_delim_string_op_v2::read_until_delim_string_op_v2(read_until_delim_string_op_v2 && other)
```

AST · строки 1985–1996

```
1986 Инициализирует — : base_from_cancellation_state<ReadHandler>( static_cast<base_from_cancellation_state<ReadHandler>&&>(other)), stream_(other.stream_), buffers_(static_cast<DynamicBuffer_v2&&>(other.buffers_)), delim_(static_cast<std::string&&>(other.delim_)), start_(other.start_), search_position_(other.search_position_), bytes_to_read_(other.bytes_to_read_), handler_(static_cast<ReadHandler&&>(other.handler_))
1995 Пустое тело функции.
```

<a id="sym-1617656"></a>

## boost::asio::detail::read_until_delim_string_op_v2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 1998 · function

```
void boost::asio::detail::read_until_delim_string_op_v2::operator ()(boost::system::error_code ec,std::size_t bytes_transferred,int start=0)
```

AST · строки 1998–2094

```
2001 Объявляет — const std::size_t not_found = (std::numeric_limits<std::size_t>::max)();
2002 Объявляет — std::size_t pos;
2003 Выбор ветви — switch (start_ = start)
2005   Ветка 1
2006     Цикл — for (;;)
2010       Операция — typedef typename DynamicBuffer_v2::const_buffers_type buffers_type;
2012       Операция — typedef buffers_iterator<buffers_type> iterator;
2013       Объявляет — buffers_type data_buffers = const_cast<const DynamicBuffer_v2&>(buffers_).data( 0, buffers_.size());
2016       Объявляет — iterator begin = iterator::begin(data_buffers);
2017       Объявляет — iterator start_pos = begin + search_position_;
2018       Объявляет — iterator end = iterator::end(data_buffers);
2021       Объявляет — std::pair<iterator, bool> result = detail::partial_search( start_pos, end, delim_.begin(), delim_.end());
2023       Если (result.first != end && result.second)
2026         Записывает в search_position_ значение result.first - begin + delim_.length()
2027         Записывает в bytes_to_read_ значение 0
2031       Иначе
2031         Если (buffers_.size() == buffers_.max_size())
2033           Записывает в search_position_ значение not_found
2034           Записывает в bytes_to_read_ значение 0
2038         Иначе
2040           Если (result.first != end)
2044             Записывает в search_position_ значение result.first - begin
2046           Иначе
2049             Записывает в search_position_ значение end - begin
2052           Записывает в bytes_to_read_ значение std::min<std::size_t>( std::max<std::size_t>(512, buffers_.capacity() - buffers_.size()), std::min<std::size_t>(65536, buffers_.max_size() - buffers_.size()))
2061       Если (!start && bytes_to_read_ == 0)
2062         Выходит из ближайшего цикла или switch — break;
2065       Записывает в pos значение buffers_.size()
2066       Вызывает buffers_.grow(bytes_to_read_)
2068       Вызывает BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "async_read_until"))
2070       Вызывает stream_.async_read_some(buffers_.data(pos, bytes_to_read_), static_cast<read_until_delim_string_op_v2&&>(*this))
2073       Завершает вызов без значения
2073       Ветка default
2074         Вызывает buffers_.shrink(bytes_to_read_ - bytes_transferred)
2075         Если (ec || bytes_transferred == 0)
2076           Выходит из ближайшего цикла или switch — break;
2077         Если (this->cancelled() != cancellation_type::none)
2079           Записывает в ec значение error::operation_aborted
2080           Выходит из ближайшего цикла или switch — break;
2084     Объявляет — const boost::system::error_code result_ec = (search_position_ == not_found) ? error::not_found : ec;
2088     Объявляет — const std::size_t result_n = (ec || search_position_ == not_found) ? 0 : search_position_;
2092     Вызывает static_cast<ReadHandler&&>(handler_)(result_ec, result_n)
```

<a id="sym-1617657"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 2108 · function

```
bool boost::asio::detail::asio_handler_is_continuation(read_until_delim_string_op_v2<AsyncReadStream,DynamicBuffer_v2,ReadHandler> * this_handler)
```

AST · строки 2108–2115

```
2112 Возвращает this_handler->start_ == 0 ? true : boost_asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-1617658"></a>

## boost::asio::detail::initiate_async_read_until_delim_string_v2::initiate_async_read_until_delim_string_v2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 2123 · function

```
boost::asio::detail::initiate_async_read_until_delim_string_v2::initiate_async_read_until_delim_string_v2(AsyncReadStream & stream)
```

AST · строки 2123–2126

```
2124 Инициализирует — : stream_(stream)
2125 Пустое тело функции.
```

<a id="sym-1617659"></a>

## boost::asio::detail::initiate_async_read_until_delim_string_v2::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 2128 · function

```
executor_type boost::asio::detail::initiate_async_read_until_delim_string_v2::get_executor() const
```

Возвращает результат stream_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2128–2131

```
2130 Возвращает stream_.get_executor()
```

<a id="sym-1617660"></a>

## boost::asio::detail::initiate_async_read_until_delim_string_v2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 2134 · function

```
void boost::asio::detail::initiate_async_read_until_delim_string_v2::operator ()(ReadHandler && handler,DynamicBuffer_v2 && buffers,const std::string & delim) const
```

AST с фрагментами · строки 2134–2148

```
2140 Вызывает BOOST_ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
2140 Операция — type_check
2142 Объявляет — non_const_lvalue<ReadHandler> handler2(handler);
2143 Вызывает read_until_delim_string_op_v2<AsyncReadStream, decay_t<DynamicBuffer_v2>, decay_t<ReadHandler>>( stream_, static_cast<DynamicBuffer_v2&&>(buffers), delim, handler2.value)(boost::system::error_code(), 0, 1)
```

<a id="sym-1617661"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 2166 · function

```
Associator<ReadHandler,DefaultCandidate>::type boost::asio::associator::get(const detail::read_until_delim_string_op_v2<AsyncReadStream,DynamicBuffer_v2,ReadHandler> & h)
```

AST · строки 2166–2171

```
2170 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1617662"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 2173 · function

```
auto boost::asio::associator::get(const detail::read_until_delim_string_op_v2<AsyncReadStream,DynamicBuffer_v2,ReadHandler> & h,const DefaultCandidate & c)
```

AST · строки 2173–2180

```
2179 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1617663"></a>

## boost::asio::detail::read_until_expr_op_v2::read_until_expr_op_v2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 2197 · function

```
boost::asio::detail::read_until_expr_op_v2::read_until_expr_op_v2(AsyncReadStream & stream,BufferSequence && buffers,const boost::basic_regex<char,Traits> & expr,ReadHandler & handler)
```

AST · строки 2197–2209

```
2199 Инициализирует — : base_from_cancellation_state<ReadHandler>( handler, enable_partial_cancellation()), stream_(stream), buffers_(static_cast<BufferSequence&&>(buffers)), expr_(expr), start_(0), search_position_(0), bytes_to_read_(0), handler_(static_cast<ReadHandler&&>(handler))
2208 Пустое тело функции.
```

<a id="sym-1617664"></a>

## boost::asio::detail::read_until_expr_op_v2::read_until_expr_op_v2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 2211 · function

```
boost::asio::detail::read_until_expr_op_v2::read_until_expr_op_v2(const read_until_expr_op_v2 & other)
```

AST · строки 2211–2221

```
2212 Инициализирует — : base_from_cancellation_state<ReadHandler>(other), stream_(other.stream_), buffers_(other.buffers_), expr_(other.expr_), start_(other.start_), search_position_(other.search_position_), bytes_to_read_(other.bytes_to_read_), handler_(other.handler_)
2220 Пустое тело функции.
```

<a id="sym-1617665"></a>

## boost::asio::detail::read_until_expr_op_v2::read_until_expr_op_v2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 2223 · function

```
boost::asio::detail::read_until_expr_op_v2::read_until_expr_op_v2(read_until_expr_op_v2 && other)
```

AST · строки 2223–2234

```
2224 Инициализирует — : base_from_cancellation_state<ReadHandler>( static_cast<base_from_cancellation_state<ReadHandler>&&>(other)), stream_(other.stream_), buffers_(static_cast<DynamicBuffer_v2&&>(other.buffers_)), expr_(other.expr_), start_(other.start_), search_position_(other.search_position_), bytes_to_read_(other.bytes_to_read_), handler_(static_cast<ReadHandler&&>(other.handler_))
2233 Пустое тело функции.
```

<a id="sym-1617666"></a>

## boost::asio::detail::read_until_expr_op_v2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 2236 · function

```
void boost::asio::detail::read_until_expr_op_v2::operator ()(boost::system::error_code ec,std::size_t bytes_transferred,int start=0)
```

AST · строки 2236–2335

```
2239 Объявляет — const std::size_t not_found = (std::numeric_limits<std::size_t>::max)();
2240 Объявляет — std::size_t pos;
2241 Выбор ветви — switch (start_ = start)
2243   Ветка 1
2244     Цикл — for (;;)
2248       Операция — typedef typename DynamicBuffer_v2::const_buffers_type buffers_type;
2250       Операция — typedef buffers_iterator<buffers_type> iterator;
2251       Объявляет — buffers_type data_buffers = const_cast<const DynamicBuffer_v2&>(buffers_).data( 0, buffers_.size());
2254       Объявляет — iterator begin = iterator::begin(data_buffers);
2255       Объявляет — iterator start_pos = begin + search_position_;
2256       Объявляет — iterator end = iterator::end(data_buffers);
2259       Объявляет — boost::match_results<iterator, typename std::vector<boost::sub_match<iterator>>::allocator_type> match_results;
2262       Объявляет — bool match = regex_search(start_pos, end, match_results, expr_, regex_match_flags());
2264       Если (match && match_results[0].matched)
2267         Записывает в search_position_ значение match_results[0].second - begin
2268         Записывает в bytes_to_read_ значение 0
2272       Иначе
2272         Если (buffers_.size() == buffers_.max_size())
2274           Записывает в search_position_ значение not_found
2275           Записывает в bytes_to_read_ значение 0
2279         Иначе
2281           Если (match)
2285             Записывает в search_position_ значение match_results[0].first - begin
2287           Иначе
2290             Записывает в search_position_ значение end - begin
2293           Записывает в bytes_to_read_ значение std::min<std::size_t>( std::max<std::size_t>(512, buffers_.capacity() - buffers_.size()), std::min<std::size_t>(65536, buffers_.max_size() - buffers_.size()))
2302       Если (!start && bytes_to_read_ == 0)
2303         Выходит из ближайшего цикла или switch — break;
2306       Записывает в pos значение buffers_.size()
2307       Вызывает buffers_.grow(bytes_to_read_)
2309       Вызывает BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "async_read_until"))
2311       Вызывает stream_.async_read_some(buffers_.data(pos, bytes_to_read_), static_cast<read_until_expr_op_v2&&>(*this))
2314       Завершает вызов без значения
2314       Ветка default
2315         Вызывает buffers_.shrink(bytes_to_read_ - bytes_transferred)
2316         Если (ec || bytes_transferred == 0)
2317           Выходит из ближайшего цикла или switch — break;
2318         Если (this->cancelled() != cancellation_type::none)
2320           Записывает в ec значение error::operation_aborted
2321           Выходит из ближайшего цикла или switch — break;
2325     Объявляет — const boost::system::error_code result_ec = (search_position_ == not_found) ? error::not_found : ec;
2329     Объявляет — const std::size_t result_n = (ec || search_position_ == not_found) ? 0 : search_position_;
2333     Вызывает static_cast<ReadHandler&&>(handler_)(result_ec, result_n)
```

<a id="sym-1617667"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 2349 · function

```
bool boost::asio::detail::asio_handler_is_continuation(read_until_expr_op_v2<AsyncReadStream,DynamicBuffer_v2,RegEx,ReadHandler> * this_handler)
```

AST · строки 2349–2356

```
2353 Возвращает this_handler->start_ == 0 ? true : boost_asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-1617668"></a>

## boost::asio::detail::initiate_async_read_until_expr_v2::initiate_async_read_until_expr_v2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 2364 · function

```
boost::asio::detail::initiate_async_read_until_expr_v2::initiate_async_read_until_expr_v2(AsyncReadStream & stream)
```

AST · строки 2364–2367

```
2365 Инициализирует — : stream_(stream)
2366 Пустое тело функции.
```

<a id="sym-1617669"></a>

## boost::asio::detail::initiate_async_read_until_expr_v2::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 2369 · function

```
executor_type boost::asio::detail::initiate_async_read_until_expr_v2::get_executor() const
```

Возвращает результат stream_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2369–2372

```
2371 Возвращает stream_.get_executor()
```

<a id="sym-1617670"></a>

## boost::asio::detail::initiate_async_read_until_expr_v2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 2375 · function

```
void boost::asio::detail::initiate_async_read_until_expr_v2::operator ()(ReadHandler && handler,DynamicBuffer_v2 && buffers,const RegEx & expr) const
```

AST с фрагментами · строки 2375–2389

```
2381 Вызывает BOOST_ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
2381 Операция — type_check
2383 Объявляет — non_const_lvalue<ReadHandler> handler2(handler);
2384 Вызывает read_until_expr_op_v2<AsyncReadStream, decay_t<DynamicBuffer_v2>, RegEx, decay_t<ReadHandler>>( stream_, static_cast<DynamicBuffer_v2&&>(buffers), expr, handler2.value)(boost::system::error_code(), 0, 1)
```

<a id="sym-1617671"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 2407 · function

```
Associator<ReadHandler,DefaultCandidate>::type boost::asio::associator::get(const detail::read_until_expr_op_v2<AsyncReadStream,DynamicBuffer_v2,RegEx,ReadHandler> & h)
```

AST · строки 2407–2412

```
2411 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1617672"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 2414 · function

```
auto boost::asio::associator::get(const detail::read_until_expr_op_v2<AsyncReadStream,DynamicBuffer_v2,RegEx,ReadHandler> & h,const DefaultCandidate & c)
```

AST · строки 2414–2421

```
2420 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1617673"></a>

## boost::asio::detail::read_until_match_op_v2::read_until_match_op_v2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 2437 · function

```
boost::asio::detail::read_until_match_op_v2::read_until_match_op_v2(AsyncReadStream & stream,BufferSequence && buffers,MatchCondition match_condition,ReadHandler & handler)
```

AST · строки 2437–2450

```
2440 Инициализирует — : base_from_cancellation_state<ReadHandler>( handler, enable_partial_cancellation()), stream_(stream), buffers_(static_cast<BufferSequence&&>(buffers)), match_condition_(match_condition), start_(0), search_position_(0), bytes_to_read_(0), handler_(static_cast<ReadHandler&&>(handler))
2449 Пустое тело функции.
```

<a id="sym-1617674"></a>

## boost::asio::detail::read_until_match_op_v2::read_until_match_op_v2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 2452 · function

```
boost::asio::detail::read_until_match_op_v2::read_until_match_op_v2(const read_until_match_op_v2 & other)
```

AST · строки 2452–2462

```
2453 Инициализирует — : base_from_cancellation_state<ReadHandler>(other), stream_(other.stream_), buffers_(other.buffers_), match_condition_(other.match_condition_), start_(other.start_), search_position_(other.search_position_), bytes_to_read_(other.bytes_to_read_), handler_(other.handler_)
2461 Пустое тело функции.
```

<a id="sym-1617675"></a>

## boost::asio::detail::read_until_match_op_v2::read_until_match_op_v2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 2464 · function

```
boost::asio::detail::read_until_match_op_v2::read_until_match_op_v2(read_until_match_op_v2 && other)
```

AST · строки 2464–2475

```
2465 Инициализирует — : base_from_cancellation_state<ReadHandler>( static_cast<base_from_cancellation_state<ReadHandler>&&>(other)), stream_(other.stream_), buffers_(static_cast<DynamicBuffer_v2&&>(other.buffers_)), match_condition_(other.match_condition_), start_(other.start_), search_position_(other.search_position_), bytes_to_read_(other.bytes_to_read_), handler_(static_cast<ReadHandler&&>(other.handler_))
2474 Пустое тело функции.
```

<a id="sym-1617676"></a>

## boost::asio::detail::read_until_match_op_v2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 2477 · function

```
void boost::asio::detail::read_until_match_op_v2::operator ()(boost::system::error_code ec,std::size_t bytes_transferred,int start=0)
```

AST · строки 2477–2572

```
2480 Объявляет — const std::size_t not_found = (std::numeric_limits<std::size_t>::max)();
2481 Объявляет — std::size_t pos;
2482 Выбор ветви — switch (start_ = start)
2484   Ветка 1
2485     Цикл — for (;;)
2489       Операция — typedef typename DynamicBuffer_v2::const_buffers_type buffers_type;
2491       Операция — typedef buffers_iterator<buffers_type> iterator;
2492       Объявляет — buffers_type data_buffers = const_cast<const DynamicBuffer_v2&>(buffers_).data( 0, buffers_.size());
2495       Объявляет — iterator begin = iterator::begin(data_buffers);
2496       Объявляет — iterator start_pos = begin + search_position_;
2497       Объявляет — iterator end = iterator::end(data_buffers);
2500       Объявляет — std::pair<iterator, bool> result = match_condition_(start_pos, end);
2501       Если (result.second)
2504         Записывает в search_position_ значение result.first - begin
2505         Записывает в bytes_to_read_ значение 0
2509       Иначе
2509         Если (buffers_.size() == buffers_.max_size())
2511           Записывает в search_position_ значение not_found
2512           Записывает в bytes_to_read_ значение 0
2516         Иначе
2518           Если (result.first != end)
2522             Записывает в search_position_ значение result.first - begin
2524           Иначе
2527             Записывает в search_position_ значение end - begin
2530           Записывает в bytes_to_read_ значение std::min<std::size_t>( std::max<std::size_t>(512, buffers_.capacity() - buffers_.size()), std::min<std::size_t>(65536, buffers_.max_size() - buffers_.size()))
2539       Если (!start && bytes_to_read_ == 0)
2540         Выходит из ближайшего цикла или switch — break;
2543       Записывает в pos значение buffers_.size()
2544       Вызывает buffers_.grow(bytes_to_read_)
2546       Вызывает BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "async_read_until"))
2548       Вызывает stream_.async_read_some(buffers_.data(pos, bytes_to_read_), static_cast<read_until_match_op_v2&&>(*this))
2551       Завершает вызов без значения
2551       Ветка default
2552         Вызывает buffers_.shrink(bytes_to_read_ - bytes_transferred)
2553         Если (ec || bytes_transferred == 0)
2554           Выходит из ближайшего цикла или switch — break;
2555         Если (this->cancelled() != cancellation_type::none)
2557           Записывает в ec значение error::operation_aborted
2558           Выходит из ближайшего цикла или switch — break;
2562     Объявляет — const boost::system::error_code result_ec = (search_position_ == not_found) ? error::not_found : ec;
2566     Объявляет — const std::size_t result_n = (ec || search_position_ == not_found) ? 0 : search_position_;
2570     Вызывает static_cast<ReadHandler&&>(handler_)(result_ec, result_n)
```

<a id="sym-1617677"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 2586 · function

```
bool boost::asio::detail::asio_handler_is_continuation(read_until_match_op_v2<AsyncReadStream,DynamicBuffer_v2,MatchCondition,ReadHandler> * this_handler)
```

AST · строки 2586–2593

```
2590 Возвращает this_handler->start_ == 0 ? true : boost_asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-1617678"></a>

## boost::asio::detail::initiate_async_read_until_match_v2::initiate_async_read_until_match_v2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 2601 · function

```
boost::asio::detail::initiate_async_read_until_match_v2::initiate_async_read_until_match_v2(AsyncReadStream & stream)
```

AST · строки 2601–2604

```
2602 Инициализирует — : stream_(stream)
2603 Пустое тело функции.
```

<a id="sym-1617679"></a>

## boost::asio::detail::initiate_async_read_until_match_v2::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 2606 · function

```
executor_type boost::asio::detail::initiate_async_read_until_match_v2::get_executor() const
```

Возвращает результат stream_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2606–2609

```
2608 Возвращает stream_.get_executor()
```

<a id="sym-1617680"></a>

## boost::asio::detail::initiate_async_read_until_match_v2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 2613 · function

```
void boost::asio::detail::initiate_async_read_until_match_v2::operator ()(ReadHandler && handler,DynamicBuffer_v2 && buffers,MatchCondition match_condition) const
```

AST с фрагментами · строки 2613–2626

```
2619 Вызывает BOOST_ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
2619 Операция — type_check
2621 Объявляет — non_const_lvalue<ReadHandler> handler2(handler);
2622 Вызывает read_until_match_op_v2<AsyncReadStream, decay_t<DynamicBuffer_v2>, MatchCondition, decay_t<ReadHandler>>( stream_, static_cast<DynamicBuffer_v2&&>(buffers), match_condition, handler2.value)(boost::system::error_code(), 0, 1)
```

<a id="sym-1617681"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 2644 · function

```
Associator<ReadHandler,DefaultCandidate>::type boost::asio::associator::get(const detail::read_until_match_op_v2<AsyncReadStream,DynamicBuffer_v2,MatchCondition,ReadHandler> & h)
```

AST · строки 2644–2649

```
2648 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1617682"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/read_until.hpp, строка 2651 · function

```
auto boost::asio::associator::get(const detail::read_until_match_op_v2<AsyncReadStream,DynamicBuffer_v2,MatchCondition,ReadHandler> & h,const DefaultCandidate & c)
```

AST · строки 2651–2658

```
2657 Возвращает Associator<ReadHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1617683"></a>

## boost::asio::detail::redirect_error_handler::redirect_error_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/redirect_error.hpp, строка 41 · function

```
boost::asio::detail::redirect_error_handler::redirect_error_handler(redirect_error_t<CompletionToken> e)
```

AST · строки 41–45

```
42 Инициализирует — : ec_(e.ec_), handler_(static_cast<CompletionToken&&>(e.token_))
44 Пустое тело функции.
```

<a id="sym-1617684"></a>

## boost::asio::detail::redirect_error_handler::redirect_error_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/redirect_error.hpp, строка 48 · function

```
boost::asio::detail::redirect_error_handler::redirect_error_handler(boost::system::error_code & ec,RedirectedHandler && h)
```

AST · строки 48–53

```
50 Инициализирует — : ec_(ec), handler_(static_cast<RedirectedHandler&&>(h))
52 Пустое тело функции.
```

<a id="sym-1617685"></a>

## boost::asio::detail::redirect_error_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/redirect_error.hpp, строка 55 · function

```
void boost::asio::detail::redirect_error_handler::operator ()()
```

AST · строки 55–58

```
57 Вызывает static_cast<Handler&&>(handler_)()
```

<a id="sym-1617686"></a>

## boost::asio::detail::redirect_error_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/redirect_error.hpp, строка 64 · function

```
enable_if_t<!is_same<decay_t<Arg>,boost::system::error_code>::value> boost::asio::detail::redirect_error_handler::operator ()(Arg && arg,Args &&...args)
```

AST · строки 64–69

```
66 Вызывает static_cast<Handler&&>(handler_)( static_cast<Arg&&>(arg), static_cast<Args&&>(args)...)
```

<a id="sym-1617687"></a>

## boost::asio::detail::redirect_error_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/redirect_error.hpp, строка 72 · function

```
void boost::asio::detail::redirect_error_handler::operator ()(const boost::system::error_code & ec,Args &&...args)
```

AST · строки 72–76

```
74 Записывает в ec_ значение ec
75 Вызывает static_cast<Handler&&>(handler_)(static_cast<Args&&>(args)...)
```

<a id="sym-1617688"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/redirect_error.hpp, строка 84 · function

```
bool boost::asio::detail::asio_handler_is_continuation(redirect_error_handler<Handler> * this_handler)
```

Возвращает результат boost_asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–89

```
87 Возвращает boost_asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-1617689"></a>

## boost::asio::async_result::init_wrapper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/redirect_error.hpp, строка 194 · function

```
void boost::asio::async_result::init_wrapper::operator ()(Handler && handler,boost::system::error_code * ec,Args &&...args)
```

AST · строки 194–201

```
197 Вызывает static_cast<Initiation&&>(*this)( detail::redirect_error_handler<decay_t<Handler>>( *ec, static_cast<Handler&&>(handler)), static_cast<Args&&>(args)...)
```

<a id="sym-1617690"></a>

## boost::asio::async_result::init_wrapper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/redirect_error.hpp, строка 204 · function

```
void boost::asio::async_result::init_wrapper::operator ()(Handler && handler,boost::system::error_code * ec,Args &&...args) const
```

AST · строки 204–211

```
207 Вызывает static_cast<const Initiation&>(*this)( detail::redirect_error_handler<decay_t<Handler>>( *ec, static_cast<Handler&&>(handler)), static_cast<Args&&>(args)...)
```

<a id="sym-1617691"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/redirect_error.hpp, строка 215 · function

```
decltype(async_initiate<conditional_t<is_const<remove_reference_t<RawCompletionToken>>::value,const CompletionToken,CompletionToken>,typename detail::redirect_error_signature<Signature>::type> (declval<init_wrapper<decay_t<Initiation>>> (),token.token_,& token.ec_,static_cast<Args &&> (args)...)) boost::asio::async_result::initiate(Initiation && initiation,RawCompletionToken && token,Args &&...args)
```

AST · строки 215–234

```
226 Возвращает async_initiate< conditional_t< is_const<remove_reference_t<RawCompletionToken>>::value, const CompletionToken, CompletionToken>, typename detail::redirect_error_signature<Signature>::type>( init_wrapper<decay_t<Initiation>>( static_cast<Initiation&&>(initiation)), token.token_, &token.ec_, static_cast<Args&&>(args)...)
```

<a id="sym-1617692"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/redirect_error.hpp, строка 243 · function

```
Associator<Handler,DefaultCandidate>::type boost::asio::associator::get(const detail::redirect_error_handler<Handler> & h)
```

AST · строки 243–247

```
246 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1617693"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/redirect_error.hpp, строка 249 · function

```
auto boost::asio::associator::get(const detail::redirect_error_handler<Handler> & h,const DefaultCandidate & c)
```

AST · строки 249–254

```
253 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1617694"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/redirect_error.hpp, строка 261 · function

```
decltype(async_initiate<Signatures...> (static_cast<Initiation &&> (initiation),redirect_error_t<default_completion_token_t<associated_executor_t<Initiation>>> (default_completion_token_t<associated_executor_t<Initiation>>{},token.ec_),static_cast<Args &&> (args)...)) boost::asio::async_result::initiate(Initiation && initiation,RawCompletionToken && token,Args &&...args)
```

AST · строки 261–279

```
272 Возвращает async_initiate<Signatures...>( static_cast<Initiation&&>(initiation), redirect_error_t< default_completion_token_t<associated_executor_t<Initiation>>>( default_completion_token_t<associated_executor_t<Initiation>>{}, token.ec_), static_cast<Args&&>(args)...)
```

<a id="sym-1617695"></a>

## boost::asio::serial_port_base::baud_rate::baud_rate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/serial_port_base.hpp, строка 24 · function

```
boost::asio::serial_port_base::baud_rate::baud_rate(unsigned int rate)
```

Границы Ctags · строки 24–27

```
26 Пустое тело функции.
```

<a id="sym-1617696"></a>

## boost::asio::serial_port_base::baud_rate::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/serial_port_base.hpp, строка 29 · function

```
unsigned int boost::asio::serial_port_base::baud_rate::value() const
```

Границы Ctags · строки 29–32

```
31 Возвращает value_
```

<a id="sym-1617697"></a>

## boost::asio::serial_port_base::flow_control::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/serial_port_base.hpp, строка 35 · function

```
serial_port_base::flow_control::type boost::asio::serial_port_base::flow_control::value() const
```

Границы Ctags · строки 35–38

```
37 Возвращает value_
```

<a id="sym-1617698"></a>

## boost::asio::serial_port_base::parity::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/serial_port_base.hpp, строка 40 · function

```
serial_port_base::parity::type boost::asio::serial_port_base::parity::value() const
```

Границы Ctags · строки 40–43

```
42 Возвращает value_
```

<a id="sym-1617699"></a>

## boost::asio::serial_port_base::stop_bits::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/serial_port_base.hpp, строка 46 · function

```
serial_port_base::stop_bits::type boost::asio::serial_port_base::stop_bits::value() const
```

Границы Ctags · строки 46–49

```
48 Возвращает value_
```

<a id="sym-1617700"></a>

## boost::asio::serial_port_base::character_size::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/serial_port_base.hpp, строка 51 · function

```
unsigned int boost::asio::serial_port_base::character_size::value() const
```

Границы Ctags · строки 51–54

```
53 Возвращает value_
```

<a id="sym-1617701"></a>

## boost::asio::serial_port_base::baud_rate::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/serial_port_base.ipp, строка 41 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::serial_port_base::baud_rate::store(BOOST_ASIO_OPTION_STORAGE & storage,boost::system::error_code & ec) const
```

Границы Ctags · строки 41–126

```
44 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
45   Записывает в storage.BaudRate значение value_
46   Ветка препроцессора — #else
47     Объявляет — speed_t baud;
48     Выбор ветви — switch (value_)
51       Ветка 0
51         Записывает в baud значение B0
51         Выходит из ближайшего цикла или switch — break;
52       Ветка 50
52         Записывает в baud значение B50
52         Выходит из ближайшего цикла или switch — break;
53       Ветка 75
53         Записывает в baud значение B75
53         Выходит из ближайшего цикла или switch — break;
54       Ветка 110
54         Записывает в baud значение B110
54         Выходит из ближайшего цикла или switch — break;
55       Ветка 134
55         Записывает в baud значение B134
55         Выходит из ближайшего цикла или switch — break;
56       Ветка 150
56         Записывает в baud значение B150
56         Выходит из ближайшего цикла или switch — break;
57       Ветка 200
57         Записывает в baud значение B200
57         Выходит из ближайшего цикла или switch — break;
58       Ветка 300
58         Записывает в baud значение B300
58         Выходит из ближайшего цикла или switch — break;
59       Ветка 600
59         Записывает в baud значение B600
59         Выходит из ближайшего цикла или switch — break;
60       Ветка 1200
60         Записывает в baud значение B1200
60         Выходит из ближайшего цикла или switch — break;
61       Ветка 1800
61         Записывает в baud значение B1800
61         Выходит из ближайшего цикла или switch — break;
62       Ветка 2400
62         Записывает в baud значение B2400
62         Выходит из ближайшего цикла или switch — break;
63       Ветка 4800
63         Записывает в baud значение B4800
63         Выходит из ближайшего цикла или switch — break;
64       Ветка 9600
64         Записывает в baud значение B9600
64         Выходит из ближайшего цикла или switch — break;
65       Ветка 19200
65         Записывает в baud значение B19200
65         Выходит из ближайшего цикла или switch — break;
66       Ветка 38400
66         Записывает в baud значение B38400
66         Выходит из ближайшего цикла или switch — break;
68       Ветка препроцессора — # ifdef B7200
69         Ветка 7200
69           Записывает в baud значение B7200
69           Выходит из ближайшего цикла или switch — break;
71       Ветка препроцессора — # ifdef B14400
72         Ветка 14400
72           Записывает в baud значение B14400
72           Выходит из ближайшего цикла или switch — break;
74       Ветка препроцессора — # ifdef B57600
75         Ветка 57600
75           Записывает в baud значение B57600
75           Выходит из ближайшего цикла или switch — break;
77       Ветка препроцессора — # ifdef B115200
78         Ветка 115200
78           Записывает в baud значение B115200
78           Выходит из ближайшего цикла или switch — break;
80       Ветка препроцессора — # ifdef B230400
81         Ветка 230400
81           Записывает в baud значение B230400
81           Выходит из ближайшего цикла или switch — break;
83       Ветка препроцессора — # ifdef B460800
84         Ветка 460800
84           Записывает в baud значение B460800
84           Выходит из ближайшего цикла или switch — break;
86       Ветка препроцессора — # ifdef B500000
87         Ветка 500000
87           Записывает в baud значение B500000
87           Выходит из ближайшего цикла или switch — break;
89       Ветка препроцессора — # ifdef B576000
90         Ветка 576000
90           Записывает в baud значение B576000
90           Выходит из ближайшего цикла или switch — break;
92       Ветка препроцессора — # ifdef B921600
93         Ветка 921600
93           Записывает в baud значение B921600
93           Выходит из ближайшего цикла или switch — break;
95       Ветка препроцессора — # ifdef B1000000
96         Ветка 1000000
96           Записывает в baud значение B1000000
96           Выходит из ближайшего цикла или switch — break;
98       Ветка препроцессора — # ifdef B1152000
99         Ветка 1152000
99           Записывает в baud значение B1152000
99           Выходит из ближайшего цикла или switch — break;
101       Ветка препроцессора — # ifdef B2000000
102         Ветка 2000000
102           Записывает в baud значение B2000000
102           Выходит из ближайшего цикла или switch — break;
104       Ветка препроцессора — # ifdef B3000000
105         Ветка 3000000
105           Записывает в baud значение B3000000
105           Выходит из ближайшего цикла или switch — break;
107       Ветка препроцессора — # ifdef B3500000
108         Ветка 3500000
108           Записывает в baud значение B3500000
108           Выходит из ближайшего цикла или switch — break;
110       Ветка препроцессора — # ifdef B4000000
111         Ветка 4000000
111           Записывает в baud значение B4000000
111           Выходит из ближайшего цикла или switch — break;
113       Ветка default
114         Записывает в ec значение boost::asio::error::invalid_argument
115         Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
117     Ветка препроцессора — # if defined(_BSD_SOURCE) || defined(_DEFAULT_SOURCE)
118       Вызывает ::cfsetspeed(&storage, baud)
119       Ветка препроцессора — # else
120         Вызывает ::cfsetispeed(&storage, baud)
121         Вызывает ::cfsetospeed(&storage, baud)
124 Записывает в ec значение boost::system::error_code()
125 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1617702"></a>

## boost::asio::serial_port_base::baud_rate::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/serial_port_base.ipp, строка 128 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::serial_port_base::baud_rate::load(const BOOST_ASIO_OPTION_STORAGE & storage,boost::system::error_code & ec)
```

Границы Ctags · строки 128–208

```
131 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
132   Записывает в value_ значение storage.BaudRate
133   Ветка препроцессора — #else
134     Объявляет — speed_t baud = ::cfgetospeed(&storage);
135     Выбор ветви — switch (baud)
138       Ветка B0
138         Записывает в value_ значение 0
138         Выходит из ближайшего цикла или switch — break;
139       Ветка B50
139         Записывает в value_ значение 50
139         Выходит из ближайшего цикла или switch — break;
140       Ветка B75
140         Записывает в value_ значение 75
140         Выходит из ближайшего цикла или switch — break;
141       Ветка B110
141         Записывает в value_ значение 110
141         Выходит из ближайшего цикла или switch — break;
142       Ветка B134
142         Записывает в value_ значение 134
142         Выходит из ближайшего цикла или switch — break;
143       Ветка B150
143         Записывает в value_ значение 150
143         Выходит из ближайшего цикла или switch — break;
144       Ветка B200
144         Записывает в value_ значение 200
144         Выходит из ближайшего цикла или switch — break;
145       Ветка B300
145         Записывает в value_ значение 300
145         Выходит из ближайшего цикла или switch — break;
146       Ветка B600
146         Записывает в value_ значение 600
146         Выходит из ближайшего цикла или switch — break;
147       Ветка B1200
147         Записывает в value_ значение 1200
147         Выходит из ближайшего цикла или switch — break;
148       Ветка B1800
148         Записывает в value_ значение 1800
148         Выходит из ближайшего цикла или switch — break;
149       Ветка B2400
149         Записывает в value_ значение 2400
149         Выходит из ближайшего цикла или switch — break;
150       Ветка B4800
150         Записывает в value_ значение 4800
150         Выходит из ближайшего цикла или switch — break;
151       Ветка B9600
151         Записывает в value_ значение 9600
151         Выходит из ближайшего цикла или switch — break;
152       Ветка B19200
152         Записывает в value_ значение 19200
152         Выходит из ближайшего цикла или switch — break;
153       Ветка B38400
153         Записывает в value_ значение 38400
153         Выходит из ближайшего цикла или switch — break;
155       Ветка препроцессора — # ifdef B7200
156         Ветка B7200
156           Записывает в value_ значение 7200
156           Выходит из ближайшего цикла или switch — break;
158       Ветка препроцессора — # ifdef B14400
159         Ветка B14400
159           Записывает в value_ значение 14400
159           Выходит из ближайшего цикла или switch — break;
161       Ветка препроцессора — # ifdef B57600
162         Ветка B57600
162           Записывает в value_ значение 57600
162           Выходит из ближайшего цикла или switch — break;
164       Ветка препроцессора — # ifdef B115200
165         Ветка B115200
165           Записывает в value_ значение 115200
165           Выходит из ближайшего цикла или switch — break;
167       Ветка препроцессора — # ifdef B230400
168         Ветка B230400
168           Записывает в value_ значение 230400
168           Выходит из ближайшего цикла или switch — break;
170       Ветка препроцессора — # ifdef B460800
171         Ветка B460800
171           Записывает в value_ значение 460800
171           Выходит из ближайшего цикла или switch — break;
173       Ветка препроцессора — # ifdef B500000
174         Ветка B500000
174           Записывает в value_ значение 500000
174           Выходит из ближайшего цикла или switch — break;
176       Ветка препроцессора — # ifdef B576000
177         Ветка B576000
177           Записывает в value_ значение 576000
177           Выходит из ближайшего цикла или switch — break;
179       Ветка препроцессора — # ifdef B921600
180         Ветка B921600
180           Записывает в value_ значение 921600
180           Выходит из ближайшего цикла или switch — break;
182       Ветка препроцессора — # ifdef B1000000
183         Ветка B1000000
183           Записывает в value_ значение 1000000
183           Выходит из ближайшего цикла или switch — break;
185       Ветка препроцессора — # ifdef B1152000
186         Ветка B1152000
186           Записывает в value_ значение 1152000
186           Выходит из ближайшего цикла или switch — break;
188       Ветка препроцессора — # ifdef B2000000
189         Ветка B2000000
189           Записывает в value_ значение 2000000
189           Выходит из ближайшего цикла или switch — break;
191       Ветка препроцессора — # ifdef B3000000
192         Ветка B3000000
192           Записывает в value_ значение 3000000
192           Выходит из ближайшего цикла или switch — break;
194       Ветка препроцессора — # ifdef B3500000
195         Ветка B3500000
195           Записывает в value_ значение 3500000
195           Выходит из ближайшего цикла или switch — break;
197       Ветка препроцессора — # ifdef B4000000
198         Ветка B4000000
198           Записывает в value_ значение 4000000
198           Выходит из ближайшего цикла или switch — break;
200       Ветка default
201         Записывает в value_ значение 0
202         Записывает в ec значение boost::asio::error::invalid_argument
203         Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
206 Записывает в ec значение boost::system::error_code()
207 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1617703"></a>

## boost::asio::serial_port_base::flow_control::flow_control

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/serial_port_base.ipp, строка 210 · function

```
boost::asio::serial_port_base::flow_control::flow_control(serial_port_base::flow_control::type t)
```

Границы Ctags · строки 210–219

```
214 Если (t != none && t != software && t != hardware)
216   Объявляет — std::out_of_range ex("invalid flow_control value");
217   Вызывает boost::asio::detail::throw_exception(ex)
```

<a id="sym-1617704"></a>

## boost::asio::serial_port_base::flow_control::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/serial_port_base.ipp, строка 221 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::serial_port_base::flow_control::store(BOOST_ASIO_OPTION_STORAGE & storage,boost::system::error_code & ec) const
```

Границы Ctags · строки 221–286

```
224 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
225   Записывает в storage.fOutxCtsFlow значение FALSE
226   Записывает в storage.fOutxDsrFlow значение FALSE
227   Записывает в storage.fTXContinueOnXoff значение TRUE
228   Записывает в storage.fDtrControl значение DTR_CONTROL_ENABLE
229   Записывает в storage.fDsrSensitivity значение FALSE
230   Записывает в storage.fOutX значение FALSE
231   Записывает в storage.fInX значение FALSE
232   Записывает в storage.fRtsControl значение RTS_CONTROL_ENABLE
233   Выбор ветви — switch (value_)
235     Ветка none
236       Выходит из ближайшего цикла или switch — break;
237     Ветка software
238       Записывает в storage.fOutX значение TRUE
239       Записывает в storage.fInX значение TRUE
240       Выходит из ближайшего цикла или switch — break;
241     Ветка hardware
242       Записывает в storage.fOutxCtsFlow значение TRUE
243       Записывает в storage.fRtsControl значение RTS_CONTROL_HANDSHAKE
244       Выходит из ближайшего цикла или switch — break;
245     Ветка default
246       Выходит из ближайшего цикла или switch — break;
248   Ветка препроцессора — #else
249     Выбор ветви — switch (value_)
251       Ветка none
252         Обновляет storage.c_iflag операцией &= с ~(IXOFF | IXON)
253       Ветка препроцессора — # if defined(_BSD_SOURCE) || defined(_DEFAULT_SOURCE)
254         Обновляет storage.c_cflag операцией &= с ~CRTSCTS
255         Ветка препроцессора — # elif defined(__QNXNTO__)
256           Обновляет storage.c_cflag операцией &= с ~(IHFLOW | OHFLOW)
258       Выходит из ближайшего цикла или switch — break;
259       Ветка software
260         Обновляет storage.c_iflag операцией |= с IXOFF | IXON
261       Ветка препроцессора — # if defined(_BSD_SOURCE) || defined(_DEFAULT_SOURCE)
262         Обновляет storage.c_cflag операцией &= с ~CRTSCTS
263         Ветка препроцессора — # elif defined(__QNXNTO__)
264           Обновляет storage.c_cflag операцией &= с ~(IHFLOW | OHFLOW)
266       Выходит из ближайшего цикла или switch — break;
267       Ветка hardware
268       Ветка препроцессора — # if defined(_BSD_SOURCE) || defined(_DEFAULT_SOURCE)
269         Обновляет storage.c_iflag операцией &= с ~(IXOFF | IXON)
270         Обновляет storage.c_cflag операцией |= с CRTSCTS
271         Выходит из ближайшего цикла или switch — break;
272         Ветка препроцессора — # elif defined(__QNXNTO__)
273           Обновляет storage.c_iflag операцией &= с ~(IXOFF | IXON)
274           Обновляет storage.c_cflag операцией |= с (IHFLOW | OHFLOW)
275           Выходит из ближайшего цикла или switch — break;
276           Ветка препроцессора — # else
277             Записывает в ec значение boost::asio::error::operation_not_supported
278             Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
280       Ветка default
281         Выходит из ближайшего цикла или switch — break;
284 Записывает в ec значение boost::system::error_code()
285 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1617705"></a>

## boost::asio::serial_port_base::flow_control::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/serial_port_base.ipp, строка 288 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::serial_port_base::flow_control::load(const BOOST_ASIO_OPTION_STORAGE & storage,boost::system::error_code & ec)
```

Границы Ctags с фрагментами · строки 288–327

```
291 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
292   Если (storage.fOutX && storage.fInX)
294     Записывает в value_ значение software
296   Иначе
296     Если (storage.fOutxCtsFlow && storage.fRtsControl == RTS_CONTROL_HANDSHAKE)
298       Записывает в value_ значение hardware
300     Иначе
302       Записывает в value_ значение none
304   Ветка препроцессора — #else
305     Если (storage.c_iflag & (IXOFF | IXON))
307       Записывает в value_ значение software
309     Ветка препроцессора — # if defined(_BSD_SOURCE) || defined(_DEFAULT_SOURCE)
310       Объявляет — else if (storage.c_cflag & CRTSCTS)
312       Записывает в value_ значение hardware
314       Ветка препроцессора — # elif defined(__QNXNTO__)
315         Объявляет — else if (storage.c_cflag & IHFLOW && storage.c_cflag & OHFLOW)
317         Записывает в value_ значение hardware
320     Операция — else { value_ = none; }
325 Записывает в ec значение boost::system::error_code()
326 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1617706"></a>

## boost::asio::serial_port_base::parity::parity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/serial_port_base.ipp, строка 329 · function

```
boost::asio::serial_port_base::parity::parity(serial_port_base::parity::type t)
```

Границы Ctags · строки 329–337

```
332 Если (t != none && t != odd && t != even)
334   Объявляет — std::out_of_range ex("invalid parity value");
335   Вызывает boost::asio::detail::throw_exception(ex)
```

<a id="sym-1617707"></a>

## boost::asio::serial_port_base::parity::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/serial_port_base.ipp, строка 339 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::serial_port_base::parity::store(BOOST_ASIO_OPTION_STORAGE & storage,boost::system::error_code & ec) const
```

Границы Ctags · строки 339–384

```
342 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
343   Выбор ветви — switch (value_)
345     Ветка none
346       Записывает в storage.fParity значение FALSE
347       Записывает в storage.Parity значение NOPARITY
348       Выходит из ближайшего цикла или switch — break;
349     Ветка odd
350       Записывает в storage.fParity значение TRUE
351       Записывает в storage.Parity значение ODDPARITY
352       Выходит из ближайшего цикла или switch — break;
353     Ветка even
354       Записывает в storage.fParity значение TRUE
355       Записывает в storage.Parity значение EVENPARITY
356       Выходит из ближайшего цикла или switch — break;
357     Ветка default
358       Выходит из ближайшего цикла или switch — break;
360   Ветка препроцессора — #else
361     Выбор ветви — switch (value_)
363       Ветка none
364         Обновляет storage.c_iflag операцией |= с IGNPAR
365         Обновляет storage.c_cflag операцией &= с ~(PARENB | PARODD)
366         Выходит из ближайшего цикла или switch — break;
367       Ветка even
368         Обновляет storage.c_iflag операцией &= с ~(IGNPAR | PARMRK)
369         Обновляет storage.c_iflag операцией |= с INPCK
370         Обновляет storage.c_cflag операцией |= с PARENB
371         Обновляет storage.c_cflag операцией &= с ~PARODD
372         Выходит из ближайшего цикла или switch — break;
373       Ветка odd
374         Обновляет storage.c_iflag операцией &= с ~(IGNPAR | PARMRK)
375         Обновляет storage.c_iflag операцией |= с INPCK
376         Обновляет storage.c_cflag операцией |= с (PARENB | PARODD)
377         Выходит из ближайшего цикла или switch — break;
378       Ветка default
379         Выходит из ближайшего цикла или switch — break;
382 Записывает в ec значение boost::system::error_code()
383 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1617708"></a>

## boost::asio::serial_port_base::parity::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/serial_port_base.ipp, строка 386 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::serial_port_base::parity::load(const BOOST_ASIO_OPTION_STORAGE & storage,boost::system::error_code & ec)
```

Границы Ctags · строки 386–421

```
389 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
390   Если (storage.Parity == EVENPARITY)
392     Записывает в value_ значение even
394   Иначе
394     Если (storage.Parity == ODDPARITY)
396       Записывает в value_ значение odd
398     Иначе
400       Записывает в value_ значение none
402   Ветка препроцессора — #else
403     Если (storage.c_cflag & PARENB)
405       Если (storage.c_cflag & PARODD)
407         Записывает в value_ значение odd
409       Иначе
411         Записывает в value_ значение even
414     Иначе
416       Записывает в value_ значение none
419 Записывает в ec значение boost::system::error_code()
420 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1617709"></a>

## boost::asio::serial_port_base::stop_bits::stop_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/serial_port_base.ipp, строка 423 · function

```
boost::asio::serial_port_base::stop_bits::stop_bits(serial_port_base::stop_bits::type t)
```

Границы Ctags · строки 423–432

```
427 Если (t != one && t != onepointfive && t != two)
429   Объявляет — std::out_of_range ex("invalid stop_bits value");
430   Вызывает boost::asio::detail::throw_exception(ex)
```

<a id="sym-1617710"></a>

## boost::asio::serial_port_base::stop_bits::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/serial_port_base.ipp, строка 434 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::serial_port_base::stop_bits::store(BOOST_ASIO_OPTION_STORAGE & storage,boost::system::error_code & ec) const
```

Границы Ctags · строки 434–468

```
437 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
438   Выбор ветви — switch (value_)
440     Ветка one
441       Записывает в storage.StopBits значение ONESTOPBIT
442       Выходит из ближайшего цикла или switch — break;
443     Ветка onepointfive
444       Записывает в storage.StopBits значение ONE5STOPBITS
445       Выходит из ближайшего цикла или switch — break;
446     Ветка two
447       Записывает в storage.StopBits значение TWOSTOPBITS
448       Выходит из ближайшего цикла или switch — break;
449     Ветка default
450       Выходит из ближайшего цикла или switch — break;
452   Ветка препроцессора — #else
453     Выбор ветви — switch (value_)
455       Ветка one
456         Обновляет storage.c_cflag операцией &= с ~CSTOPB
457         Выходит из ближайшего цикла или switch — break;
458       Ветка two
459         Обновляет storage.c_cflag операцией |= с CSTOPB
460         Выходит из ближайшего цикла или switch — break;
461       Ветка default
462         Записывает в ec значение boost::asio::error::operation_not_supported
463         Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
466 Записывает в ec значение boost::system::error_code()
467 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1617711"></a>

## boost::asio::serial_port_base::stop_bits::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/serial_port_base.ipp, строка 470 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::serial_port_base::stop_bits::load(const BOOST_ASIO_OPTION_STORAGE & storage,boost::system::error_code & ec)
```

Границы Ctags · строки 470–495

```
473 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
474   Если (storage.StopBits == ONESTOPBIT)
476     Записывает в value_ значение one
478   Иначе
478     Если (storage.StopBits == ONE5STOPBITS)
480       Записывает в value_ значение onepointfive
482     Иначе
482       Если (storage.StopBits == TWOSTOPBITS)
484         Записывает в value_ значение two
486       Иначе
488         Записывает в value_ значение one
490   Ветка препроцессора — #else
491     Записывает в value_ значение (storage.c_cflag & CSTOPB) ? two : one
493 Записывает в ec значение boost::system::error_code()
494 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1617712"></a>

## boost::asio::serial_port_base::character_size::character_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/serial_port_base.ipp, строка 497 · function

```
boost::asio::serial_port_base::character_size::character_size(unsigned int t)
```

Границы Ctags · строки 497–505

```
500 Если (t < 5 || t > 8)
502   Объявляет — std::out_of_range ex("invalid character_size value");
503   Вызывает boost::asio::detail::throw_exception(ex)
```

<a id="sym-1617713"></a>

## boost::asio::serial_port_base::character_size::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/serial_port_base.ipp, строка 507 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::serial_port_base::character_size::store(BOOST_ASIO_OPTION_STORAGE & storage,boost::system::error_code & ec) const
```

Границы Ctags · строки 507–525

```
510 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
511   Записывает в storage.ByteSize значение value_
512   Ветка препроцессора — #else
513     Обновляет storage.c_cflag операцией &= с ~CSIZE
514     Выбор ветви — switch (value_)
516       Ветка 5
516         Обновляет storage.c_cflag операцией |= с CS5
516         Выходит из ближайшего цикла или switch — break;
517       Ветка 6
517         Обновляет storage.c_cflag операцией |= с CS6
517         Выходит из ближайшего цикла или switch — break;
518       Ветка 7
518         Обновляет storage.c_cflag операцией |= с CS7
518         Выходит из ближайшего цикла или switch — break;
519       Ветка 8
519         Обновляет storage.c_cflag операцией |= с CS8
519         Выходит из ближайшего цикла или switch — break;
520       Ветка default
520         Выходит из ближайшего цикла или switch — break;
523 Записывает в ec значение boost::system::error_code()
524 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1617714"></a>

## boost::asio::serial_port_base::character_size::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/serial_port_base.ipp, строка 527 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::serial_port_base::character_size::load(const BOOST_ASIO_OPTION_STORAGE & storage,boost::system::error_code & ec)
```

Границы Ctags · строки 527–545

```
530 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
531   Записывает в value_ значение storage.ByteSize
532   Ветка препроцессора — #else
533     Если ((storage.c_cflag & CSIZE) == CS5)
533       Записывает в value_ значение 5
534     Иначе
534       Если ((storage.c_cflag & CSIZE) == CS6)
534         Записывает в value_ значение 6
535       Иначе
535         Если ((storage.c_cflag & CSIZE) == CS7)
535           Записывает в value_ значение 7
536         Иначе
536           Если ((storage.c_cflag & CSIZE) == CS8)
536             Записывает в value_ значение 8
537           Иначе
540             Записывает в value_ значение 8
543 Записывает в ec значение boost::system::error_code()
544 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1617715"></a>

## boost::asio::detail::spawned_thread_rethrow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 47 · function

```
void boost::asio::detail::spawned_thread_rethrow(void * ex)
```

AST · строки 47–51

```
49 Если (*static_cast<exception_ptr*>(ex))
50   Вызывает rethrow_exception(*static_cast<exception_ptr*>(ex))
```

<a id="sym-1617716"></a>

## boost::asio::detail::spawned_fiber_thread::spawned_fiber_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 62 · function

```
boost::asio::detail::spawned_fiber_thread::spawned_fiber_thread(fiber_type && caller)
```

AST · строки 62–67

```
63 Инициализирует — : caller_(static_cast<fiber_type&&>(caller)), on_suspend_fn_(0), on_suspend_arg_(0)
66 Пустое тело функции.
```

<a id="sym-1617717"></a>

## boost::asio::detail::spawned_fiber_thread::spawn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 70 · function

```
spawned_thread_base * boost::asio::detail::spawned_fiber_thread::spawn(allocator_arg_t,StackAllocator && stack_allocator,F && f,cancellation_slot parent_cancel_slot=cancellation_slot (),cancellation_state cancel_state=cancellation_state ())
```

AST · строки 70–86

```
76 Объявляет — spawned_fiber_thread* spawned_thread = 0;
77 Объявляет — fiber_type callee(allocator_arg_t(), static_cast<StackAllocator&&>(stack_allocator), entry_point<decay_t<F>>( static_cast<F&&>(f), &spawned_thread));
81 Записывает в callee значение fiber_type(static_cast<fiber_type&&>(callee)).resume()
82 Записывает в spawned_thread->callee_ значение static_cast<fiber_type&&>(callee)
83 Записывает в spawned_thread->parent_cancellation_slot_ значение parent_cancel_slot
84 Записывает в spawned_thread->cancellation_state_ значение cancel_state
85 Возвращает spawned_thread
```

<a id="sym-1617718"></a>

## boost::asio::detail::spawned_fiber_thread::spawn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 89 · function

```
spawned_thread_base * boost::asio::detail::spawned_fiber_thread::spawn(F && f,cancellation_slot parent_cancel_slot=cancellation_slot (),cancellation_state cancel_state=cancellation_state ())
```

AST · строки 89–95

```
93 Возвращает spawn(allocator_arg_t(), boost::context::fixedsize_stack(), static_cast<F&&>(f), parent_cancel_slot, cancel_state)
```

<a id="sym-1617719"></a>

## boost::asio::detail::spawned_fiber_thread::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 97 · function

```
void boost::asio::detail::spawned_fiber_thread::resume()
```

AST · строки 97–107

```
99 Записывает в callee_ значение fiber_type(static_cast<fiber_type&&>(callee_)).resume()
100 Если (on_suspend_fn_)
102   Объявляет — void (*fn)(void*) = on_suspend_fn_;
103   Объявляет — void* arg = on_suspend_arg_;
104   Записывает в on_suspend_fn_ значение 0
105   Вызывает fn(arg)
```

<a id="sym-1617720"></a>

## boost::asio::detail::spawned_fiber_thread::suspend_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 109 · function

```
void boost::asio::detail::spawned_fiber_thread::suspend_with(void (* fn)(void *),void * arg)
```

AST · строки 109–118

```
111 Если (throw_if_cancelled_)
112   Если (!!cancellation_state_.cancelled())
113     Вызывает throw_error(boost::asio::error::operation_aborted, "yield")
114 Записывает в has_context_switched_ значение true
115 Записывает в on_suspend_fn_ значение fn
116 Записывает в on_suspend_arg_ значение arg
117 Записывает в caller_ значение fiber_type(static_cast<fiber_type&&>(caller_)).resume()
```

<a id="sym-1617721"></a>

## boost::asio::detail::spawned_fiber_thread::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 120 · function

```
void boost::asio::detail::spawned_fiber_thread::destroy()
```

AST · строки 120–125

```
122 Объявляет — fiber_type callee = static_cast<fiber_type&&>(callee_);
123 Если (terminal_)
124   Вызывает fiber_type(static_cast<fiber_type&&>(callee)).resume()
```

<a id="sym-1617722"></a>

## boost::asio::detail::spawned_fiber_thread::entry_point::entry_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 133 · function

```
boost::asio::detail::spawned_fiber_thread::entry_point::entry_point(F && f,spawned_fiber_thread ** spawned_thread_out)
```

AST · строки 133–138

```
135 Инициализирует — : function_(static_cast<F&&>(f)), spawned_thread_out_(spawned_thread_out)
137 Пустое тело функции.
```

<a id="sym-1617723"></a>

## boost::asio::detail::spawned_fiber_thread::entry_point::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 140 · function

```
fiber_type boost::asio::detail::spawned_fiber_thread::entry_point::operator ()(fiber_type && caller)
```

AST с фрагментами · строки 140–169

```
142 Объявляет — Function function(static_cast<Function&&>(function_));
143 Объявляет — spawned_fiber_thread spawned_thread( static_cast<fiber_type&&>(caller));
145 Записывает в *spawned_thread_out_ значение &spawned_thread
146 Записывает в spawned_thread_out_ значение 0
147 Вызывает spawned_thread.suspend()
148 Ветка препроцессора — #if !defined(BOOST_ASIO_NO_EXCEPTIONS)
149   Фрагмент с неоднозначным синтаксисом — try
152 Вызывает function(&spawned_thread)
153 Записывает в spawned_thread.terminal_ значение true
154 Вызывает spawned_thread.suspend()
156 Ветка препроцессора — #if !defined(BOOST_ASIO_NO_EXCEPTIONS)
157   Вложенное определение — catch (const boost::context::detail::forced_unwind&)
161   Вложенное определение — catch (...)
168 Возвращает static_cast<fiber_type&&>(spawned_thread.caller_)
```

<a id="sym-1617724"></a>

## boost::asio::detail::spawned_thread_resumer::spawned_thread_resumer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 194 · function

```
boost::asio::detail::spawned_thread_resumer::spawned_thread_resumer(spawned_thread_base * spawned_thread)
```

AST · строки 194–197

```
195 Инициализирует — : spawned_thread_(spawned_thread)
196 Пустое тело функции.
```

<a id="sym-1617725"></a>

## boost::asio::detail::spawned_thread_resumer::spawned_thread_resumer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 199 · function

```
boost::asio::detail::spawned_thread_resumer::spawned_thread_resumer(spawned_thread_resumer && other)
```

AST · строки 199–203

```
200 Инициализирует — : spawned_thread_(other.spawned_thread_)
202 Записывает в other.spawned_thread_ значение 0
```

<a id="sym-1617726"></a>

## boost::asio::detail::spawned_thread_resumer::~spawned_thread_resumer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 205 · function

```
boost::asio::detail::spawned_thread_resumer::~spawned_thread_resumer()
```

AST · строки 205–209

```
207 Если (spawned_thread_)
208   Вызывает spawned_thread_->destroy()
```

<a id="sym-1617727"></a>

## boost::asio::detail::spawned_thread_resumer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 211 · function

```
void boost::asio::detail::spawned_thread_resumer::operator ()()
```

AST · строки 211–215

```
213 Вызывает spawned_thread_->attach(&spawned_thread_)
214 Вызывает spawned_thread_->resume()
```

<a id="sym-1617728"></a>

## boost::asio::detail::spawned_thread_destroyer::spawned_thread_destroyer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 225 · function

```
boost::asio::detail::spawned_thread_destroyer::spawned_thread_destroyer(spawned_thread_base * spawned_thread)
```

AST · строки 225–229

```
226 Инициализирует — : spawned_thread_(spawned_thread)
228 Вызывает spawned_thread->detach()
```

<a id="sym-1617729"></a>

## boost::asio::detail::spawned_thread_destroyer::spawned_thread_destroyer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 231 · function

```
boost::asio::detail::spawned_thread_destroyer::spawned_thread_destroyer(spawned_thread_destroyer && other)
```

AST · строки 231–235

```
232 Инициализирует — : spawned_thread_(other.spawned_thread_)
234 Записывает в other.spawned_thread_ значение 0
```

<a id="sym-1617730"></a>

## boost::asio::detail::spawned_thread_destroyer::~spawned_thread_destroyer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 237 · function

```
boost::asio::detail::spawned_thread_destroyer::~spawned_thread_destroyer()
```

AST · строки 237–241

```
239 Если (spawned_thread_)
240   Вызывает spawned_thread_->destroy()
```

<a id="sym-1617731"></a>

## boost::asio::detail::spawned_thread_destroyer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 243 · function

```
void boost::asio::detail::spawned_thread_destroyer::operator ()()
```

AST · строки 243–250

```
245 Если (spawned_thread_)
247   Вызывает spawned_thread_->destroy()
248   Записывает в spawned_thread_ значение 0
```

<a id="sym-1617732"></a>

## boost::asio::detail::spawn_handler_base::spawn_handler_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 264 · function

```
boost::asio::detail::spawn_handler_base::spawn_handler_base(const basic_yield_context<Executor> & yield)
```

AST · строки 264–269

```
265 Инициализирует — : yield_(yield), spawned_thread_(yield.spawned_thread_)
268 Вызывает spawned_thread_->detach()
```

<a id="sym-1617733"></a>

## boost::asio::detail::spawn_handler_base::spawn_handler_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 271 · function

```
boost::asio::detail::spawn_handler_base::spawn_handler_base(spawn_handler_base && other)
```

AST · строки 271–277

```
272 Инициализирует — : yield_(other.yield_), spawned_thread_(other.spawned_thread_)
276 Записывает в other.spawned_thread_ значение 0
```

<a id="sym-1617734"></a>

## boost::asio::detail::spawn_handler_base::~spawn_handler_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 279 · function

```
boost::asio::detail::spawn_handler_base::~spawn_handler_base()
```

AST · строки 279–283

```
281 Если (spawned_thread_)
282   Вызывает (post)(yield_.executor_, spawned_thread_destroyer(spawned_thread_))
```

<a id="sym-1617735"></a>

## boost::asio::detail::spawn_handler_base::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 285 · function

```
executor_type boost::asio::detail::spawn_handler_base::get_executor() const
```

AST · строки 285–288

```
287 Возвращает yield_.executor_
```

<a id="sym-1617736"></a>

## boost::asio::detail::spawn_handler_base::get_cancellation_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 290 · function

```
cancellation_slot_type boost::asio::detail::spawn_handler_base::get_cancellation_slot() const
```

Возвращает результат spawned_thread_->get_cancellation_slot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–293

```
292 Возвращает spawned_thread_->get_cancellation_slot()
```

<a id="sym-1617737"></a>

## boost::asio::detail::spawn_handler_base::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 295 · function

```
void boost::asio::detail::spawn_handler_base::resume()
```

AST · строки 295–300

```
297 Объявляет — spawned_thread_resumer resumer(spawned_thread_);
298 Записывает в spawned_thread_ значение 0
299 Вызывает resumer()
```

<a id="sym-1617738"></a>

## boost::asio::detail::spawn_handler::spawn_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 320 · function

```
boost::asio::detail::spawn_handler::spawn_handler(const basic_yield_context<Executor> & yield,result_type &)
```

AST · строки 320–323

```
321 Инициализирует — : spawn_handler_base<Executor>(yield)
322 Пустое тело функции.
```

<a id="sym-1617739"></a>

## boost::asio::detail::spawn_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 325 · function

```
void boost::asio::detail::spawn_handler::operator ()()
```

Передаёт управление this->resume без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 325–328

```
327 Вызывает this->resume()
```

<a id="sym-1617740"></a>

## boost::asio::detail::spawn_handler::on_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 330 · function

```
return_type boost::asio::detail::spawn_handler::on_resume(result_type &)
```

AST · строки 330–332

```
331 Пустое тело функции.
```

<a id="sym-1617741"></a>

## boost::asio::detail::spawn_handler::spawn_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 343 · function

```
boost::asio::detail::spawn_handler::spawn_handler(const basic_yield_context<Executor> & yield,result_type & result)
```

AST · строки 343–347

```
344 Инициализирует — : spawn_handler_base<Executor>(yield), result_(result)
346 Пустое тело функции.
```

<a id="sym-1617742"></a>

## boost::asio::detail::spawn_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 349 · function

```
void boost::asio::detail::spawn_handler::operator ()(boost::system::error_code ec)
```

AST · строки 349–359

```
351 Если (this->yield_.ec_)
353   Записывает в *this->yield_.ec_ значение ec
354   Записывает в result_ значение 0
356 Иначе
357   Записывает в result_ значение &ec
358 Вызывает this->resume()
```

<a id="sym-1617743"></a>

## boost::asio::detail::spawn_handler::on_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 361 · function

```
return_type boost::asio::detail::spawn_handler::on_resume(result_type & result)
```

AST · строки 361–365

```
363 Если (result)
364   Вызывает throw_error(*result)
```

<a id="sym-1617744"></a>

## boost::asio::detail::spawn_handler::spawn_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 380 · function

```
boost::asio::detail::spawn_handler::spawn_handler(const basic_yield_context<Executor> & yield,result_type & result)
```

AST · строки 380–384

```
381 Инициализирует — : spawn_handler_base<Executor>(yield), result_(result)
383 Пустое тело функции.
```

<a id="sym-1617745"></a>

## boost::asio::detail::spawn_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 386 · function

```
void boost::asio::detail::spawn_handler::operator ()(Disposition d)
```

AST · строки 386–390

```
388 Записывает в result_ значение detail::addressof(d)
389 Вызывает this->resume()
```

<a id="sym-1617746"></a>

## boost::asio::detail::spawn_handler::on_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 392 · function

```
return_type boost::asio::detail::spawn_handler::on_resume(result_type & result)
```

AST · строки 392–396

```
394 Если (*result != no_error)
395   Вызывает boost::asio::throw_exception(static_cast<Disposition&&>(*result))
```

<a id="sym-1617747"></a>

## boost::asio::detail::spawn_handler::spawn_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 411 · function

```
boost::asio::detail::spawn_handler::spawn_handler(const basic_yield_context<Executor> & yield,result_type & result)
```

AST · строки 411–415

```
412 Инициализирует — : spawn_handler_base<Executor>(yield), result_(result)
414 Пустое тело функции.
```

<a id="sym-1617748"></a>

## boost::asio::detail::spawn_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 417 · function

```
void boost::asio::detail::spawn_handler::operator ()(T value)
```

AST · строки 417–421

```
419 Записывает в result_ значение detail::addressof(value)
420 Вызывает this->resume()
```

<a id="sym-1617749"></a>

## boost::asio::detail::spawn_handler::on_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 423 · function

```
return_type boost::asio::detail::spawn_handler::on_resume(result_type & result)
```

AST · строки 423–426

```
425 Возвращает static_cast<return_type&&>(*result)
```

<a id="sym-1617750"></a>

## boost::asio::detail::spawn_handler::spawn_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 445 · function

```
boost::asio::detail::spawn_handler::spawn_handler(const basic_yield_context<Executor> & yield,result_type & result)
```

AST · строки 445–449

```
446 Инициализирует — : spawn_handler_base<Executor>(yield), result_(result)
448 Пустое тело функции.
```

<a id="sym-1617751"></a>

## boost::asio::detail::spawn_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 451 · function

```
void boost::asio::detail::spawn_handler::operator ()(boost::system::error_code ec,T value)
```

AST · строки 451–462

```
453 Если (this->yield_.ec_)
455   Записывает в *this->yield_.ec_ значение ec
456   Записывает в result_.ec_ значение 0
458 Иначе
459   Записывает в result_.ec_ значение &ec
460 Записывает в result_.value_ значение detail::addressof(value)
461 Вызывает this->resume()
```

<a id="sym-1617752"></a>

## boost::asio::detail::spawn_handler::on_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 464 · function

```
return_type boost::asio::detail::spawn_handler::on_resume(result_type & result)
```

AST · строки 464–469

```
466 Если (result.ec_)
467   Вызывает throw_error(*result.ec_)
468 Возвращает static_cast<return_type&&>(*result.value_)
```

<a id="sym-1617753"></a>

## boost::asio::detail::spawn_handler::spawn_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 489 · function

```
boost::asio::detail::spawn_handler::spawn_handler(const basic_yield_context<Executor> & yield,result_type & result)
```

AST · строки 489–493

```
490 Инициализирует — : spawn_handler_base<Executor>(yield), result_(result)
492 Пустое тело функции.
```

<a id="sym-1617754"></a>

## boost::asio::detail::spawn_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 495 · function

```
void boost::asio::detail::spawn_handler::operator ()(Disposition d,T value)
```

AST · строки 495–500

```
497 Записывает в result_.disposition_ значение detail::addressof(d)
498 Записывает в result_.value_ значение detail::addressof(value)
499 Вызывает this->resume()
```

<a id="sym-1617755"></a>

## boost::asio::detail::spawn_handler::on_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 502 · function

```
return_type boost::asio::detail::spawn_handler::on_resume(result_type & result)
```

AST · строки 502–510

```
504 Если (*result.disposition_ != no_error)
506   Вызывает boost::asio::throw_exception( static_cast<Disposition&&>(*result.disposition_))
509 Возвращает static_cast<return_type&&>(*result.value_)
```

<a id="sym-1617756"></a>

## boost::asio::detail::spawn_handler::spawn_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 526 · function

```
boost::asio::detail::spawn_handler::spawn_handler(const basic_yield_context<Executor> & yield,result_type & result)
```

AST · строки 526–530

```
527 Инициализирует — : spawn_handler_base<Executor>(yield), result_(result)
529 Пустое тело функции.
```

<a id="sym-1617757"></a>

## boost::asio::detail::spawn_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 533 · function

```
void boost::asio::detail::spawn_handler::operator ()(Args &&...args)
```

AST · строки 533–538

```
535 Объявляет — return_type value(static_cast<Args&&>(args)...);
536 Записывает в result_ значение detail::addressof(value)
537 Вызывает this->resume()
```

<a id="sym-1617758"></a>

## boost::asio::detail::spawn_handler::on_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 540 · function

```
return_type boost::asio::detail::spawn_handler::on_resume(result_type & result)
```

AST · строки 540–543

```
542 Возвращает static_cast<return_type&&>(*result)
```

<a id="sym-1617759"></a>

## boost::asio::detail::spawn_handler::spawn_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 562 · function

```
boost::asio::detail::spawn_handler::spawn_handler(const basic_yield_context<Executor> & yield,result_type & result)
```

AST · строки 562–566

```
563 Инициализирует — : spawn_handler_base<Executor>(yield), result_(result)
565 Пустое тело функции.
```

<a id="sym-1617760"></a>

## boost::asio::detail::spawn_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 569 · function

```
void boost::asio::detail::spawn_handler::operator ()(boost::system::error_code ec,Args &&...args)
```

AST · строки 569–582

```
572 Объявляет — return_type value(static_cast<Args&&>(args)...);
573 Если (this->yield_.ec_)
575   Записывает в *this->yield_.ec_ значение ec
576   Записывает в result_.ec_ значение 0
578 Иначе
579   Записывает в result_.ec_ значение &ec
580 Записывает в result_.value_ значение detail::addressof(value)
581 Вызывает this->resume()
```

<a id="sym-1617761"></a>

## boost::asio::detail::spawn_handler::on_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 584 · function

```
return_type boost::asio::detail::spawn_handler::on_resume(result_type & result)
```

AST · строки 584–589

```
586 Если (result.ec_)
587   Вызывает throw_error(*result.ec_)
588 Возвращает static_cast<return_type&&>(*result.value_)
```

<a id="sym-1617762"></a>

## boost::asio::detail::spawn_handler::spawn_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 609 · function

```
boost::asio::detail::spawn_handler::spawn_handler(const basic_yield_context<Executor> & yield,result_type & result)
```

AST · строки 609–613

```
610 Инициализирует — : spawn_handler_base<Executor>(yield), result_(result)
612 Пустое тело функции.
```

<a id="sym-1617763"></a>

## boost::asio::detail::spawn_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 616 · function

```
void boost::asio::detail::spawn_handler::operator ()(Disposition d,Args &&...args)
```

AST · строки 616–622

```
618 Объявляет — return_type value(static_cast<Args&&>(args)...);
619 Записывает в result_.disposition_ значение detail::addressof(d)
620 Записывает в result_.value_ значение detail::addressof(value)
621 Вызывает this->resume()
```

<a id="sym-1617764"></a>

## boost::asio::detail::spawn_handler::on_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 624 · function

```
return_type boost::asio::detail::spawn_handler::on_resume(result_type & result)
```

AST · строки 624–632

```
626 Если (*result.disposition_ != no_error)
628   Вызывает boost::asio::throw_exception( static_cast<Disposition&&>(*result.disposition_))
631 Возвращает static_cast<return_type&&>(*result.value_)
```

<a id="sym-1617765"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 639 · function

```
bool boost::asio::detail::asio_handler_is_continuation(spawn_handler<Executor,Signature> *)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 639–642

```
641 Возвращает true
```

<a id="sym-1617766"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 658 · function

```
return_type boost::asio::async_result::initiate(Initiation && init,const basic_yield_context<Executor> & yield,InitArgs &&...init_args)
```

AST с фрагментами · строки 658–674

```
662 Объявляет — typename handler_type::result_type result = typename handler_type::result_type();
665 Вызывает yield.spawned_thread_->suspend_with( [&]() { static_cast<Initiation&&>(init)( handler_type(yield, result), static_cast<InitArgs&&>(init_args)...); })
673 Возвращает handler_type::on_resume(result)
```

<a id="sym-1617767"></a>

## boost::asio::async_result::initiate::__anon7bbc29c50102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 667 · function

```
boost::asio::async_result::initiate::__anon7bbc29c50102()
```

Лямбда AST · строки 667–671

```
666 Захват лямбды — [&]
668 Вызывает static_cast<Initiation&&>(init)( handler_type(yield, result), static_cast<InitArgs&&>(init_args)...)
```

<a id="sym-1617768"></a>

## boost::asio::async_result::suspend_with_helper::do_invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 687 · function

```
void boost::asio::async_result::suspend_with_helper::do_invoke(detail::index_sequence<I...>)
```

AST · строки 687–692

```
689 Вызывает static_cast<Initiation&&>(init_)( handler_type(yield_, result_), static_cast<InitArgs&&>(std::get<I>(init_args_))...)
```

<a id="sym-1617769"></a>

## boost::asio::async_result::suspend_with_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 694 · function

```
void boost::asio::async_result::suspend_with_helper::operator ()()
```

AST · строки 694–697

```
696 Вызывает this->do_invoke(detail::make_index_sequence<sizeof...(InitArgs)>())
```

<a id="sym-1617770"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 701 · function

```
return_type boost::asio::async_result::initiate(Initiation && init,const basic_yield_context<Executor> & yield,InitArgs &&...init_args)
```

AST с фрагментами · строки 701–715

```
705 Объявляет — typename handler_type::result_type result = typename handler_type::result_type();
708 Вызывает yield.spawned_thread_->suspend_with( suspend_with_helper<Initiation, InitArgs...>{ result, static_cast<Initiation&&>(init), yield, std::tuple<InitArgs&&...>( static_cast<InitArgs&&>(init_args)...)})
714 Возвращает handler_type::on_resume(result)
```

<a id="sym-1617771"></a>

## boost::asio::detail::spawn_entry_point::spawn_entry_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 729 · function

```
boost::asio::detail::spawn_entry_point::spawn_entry_point(const Executor & ex,F && f,H && h)
```

AST · строки 729–736

```
731 Инициализирует — : executor_(ex), function_(static_cast<F&&>(f)), handler_(static_cast<H&&>(h)), work_(handler_, executor_)
735 Пустое тело функции.
```

<a id="sym-1617772"></a>

## boost::asio::detail::spawn_entry_point::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 738 · function

```
void boost::asio::detail::spawn_entry_point::operator ()(spawned_thread_base * spawned_thread)
```

AST · строки 738–743

```
740 Объявляет — const basic_yield_context<Executor> yield(spawned_thread, executor_);
741 Вызывает this->call(yield, void_type<result_of_t<Function(basic_yield_context<Executor>)>>())
```

<a id="sym-1617773"></a>

## boost::asio::detail::spawn_entry_point::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 746 · function

```
void boost::asio::detail::spawn_entry_point::call(const basic_yield_context<Executor> & yield,void_type<void>)
```

AST с фрагментами · строки 746–775

```
748 Ветка препроцессора — #if !defined(BOOST_ASIO_NO_EXCEPTIONS)
749   Фрагмент с неоднозначным синтаксисом — try
752 Вызывает function_(yield)
753 Если (!yield.spawned_thread_->has_context_switched())
754   Вызывает (post)(yield)
755 Объявляет — detail::binder1<Handler, exception_ptr> handler(handler_, exception_ptr());
757 Вызывает work_.complete(handler, handler.handler_)
759 Ветка препроцессора — #if !defined(BOOST_ASIO_NO_EXCEPTIONS)
760   Ветка препроцессора — # if defined(BOOST_ASIO_HAS_BOOST_CONTEXT_FIBER)
761     Вложенное определение — catch (const boost::context::detail::forced_unwind&)
766   Вложенное определение — catch (...)
```

<a id="sym-1617774"></a>

## boost::asio::detail::spawn_entry_point::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 778 · function

```
void boost::asio::detail::spawn_entry_point::call(const basic_yield_context<Executor> & yield,void_type<T>)
```

AST с фрагментами · строки 778–809

```
780 Ветка препроцессора — #if !defined(BOOST_ASIO_NO_EXCEPTIONS)
781   Фрагмент с неоднозначным синтаксисом — try
784 Объявляет — T result(function_(yield));
785 Если (!yield.spawned_thread_->has_context_switched())
786   Вызывает (post)(yield)
787 Объявляет — detail::move_binder2<Handler, exception_ptr, T> handler(0, static_cast<Handler&&>(handler_), exception_ptr(), static_cast<T&&>(result));
790 Вызывает work_.complete(handler, handler.handler_)
792 Ветка препроцессора — #if !defined(BOOST_ASIO_NO_EXCEPTIONS)
793   Ветка препроцессора — # if defined(BOOST_ASIO_HAS_BOOST_CONTEXT_FIBER)
794     Вложенное определение — catch (const boost::context::detail::forced_unwind&)
799   Вложенное определение — catch (...)
```

<a id="sym-1617775"></a>

## boost::asio::detail::spawn_cancellation_signal_emitter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 822 · function

```
void boost::asio::detail::spawn_cancellation_signal_emitter::operator ()()
```

Передаёт управление signal_->emit с аргументами type_. Сам вызов записан как отдельная инструкция.

AST · строки 822–825

```
824 Вызывает signal_->emit(type_)
```

<a id="sym-1617776"></a>

## boost::asio::detail::spawn_cancellation_handler::spawn_cancellation_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 832 · function

```
boost::asio::detail::spawn_cancellation_handler::spawn_cancellation_handler(const Handler &,const Executor & ex)
```

AST · строки 832–835

```
833 Инициализирует — : ex_(ex)
834 Пустое тело функции.
```

<a id="sym-1617777"></a>

## boost::asio::detail::spawn_cancellation_handler::slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 837 · function

```
cancellation_slot boost::asio::detail::spawn_cancellation_handler::slot()
```

Возвращает результат signal_.slot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 837–840

```
839 Возвращает signal_.slot()
```

<a id="sym-1617778"></a>

## boost::asio::detail::spawn_cancellation_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 842 · function

```
void boost::asio::detail::spawn_cancellation_handler::operator ()(cancellation_type_t type)
```

AST · строки 842–846

```
844 Объявляет — spawn_cancellation_signal_emitter emitter = { &signal_, type };
845 Вызывает (dispatch)(ex_, emitter)
```

<a id="sym-1617779"></a>

## boost::asio::detail::spawn_cancellation_handler::spawn_cancellation_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 864 · function

```
boost::asio::detail::spawn_cancellation_handler::spawn_cancellation_handler(const Handler &,const Executor &)
```

AST · строки 864–866

```
865 Пустое тело функции.
```

<a id="sym-1617780"></a>

## boost::asio::detail::spawn_cancellation_handler::slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 868 · function

```
cancellation_slot boost::asio::detail::spawn_cancellation_handler::slot()
```

Возвращает результат signal_.slot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 868–871

```
870 Возвращает signal_.slot()
```

<a id="sym-1617781"></a>

## boost::asio::detail::spawn_cancellation_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 873 · function

```
void boost::asio::detail::spawn_cancellation_handler::operator ()(cancellation_type_t type)
```

Передаёт управление signal_.emit с аргументами type. Сам вызов записан как отдельная инструкция.

AST · строки 873–876

```
875 Вызывает signal_.emit(type)
```

<a id="sym-1617782"></a>

## boost::asio::detail::initiate_spawn::initiate_spawn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 888 · function

```
boost::asio::detail::initiate_spawn::initiate_spawn(const executor_type & ex)
```

AST · строки 888–891

```
889 Инициализирует — : executor_(ex)
890 Пустое тело функции.
```

<a id="sym-1617783"></a>

## boost::asio::detail::initiate_spawn::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 893 · function

```
executor_type boost::asio::detail::initiate_spawn::get_executor() const
```

AST · строки 893–896

```
895 Возвращает executor_
```

<a id="sym-1617784"></a>

## boost::asio::detail::initiate_spawn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 899 · function

```
void boost::asio::detail::initiate_spawn::operator ()(Handler && handler,F && f) const
```

AST · строки 899–928

```
902 Операция — typedef decay_t<Handler> handler_type;
903 Операция — typedef decay_t<F> function_type;
904 Операция — typedef spawn_cancellation_handler< handler_type, Executor> cancel_handler_type;
907 Объявляет — associated_cancellation_slot_t<handler_type> slot = boost::asio::get_associated_cancellation_slot(handler);
910 Объявляет — cancel_handler_type* cancel_handler = slot.is_connected() ? &slot.template emplace<cancel_handler_type>(handler, executor_) : 0;
914 Объявляет — cancellation_slot proxy_slot( cancel_handler ? cancel_handler->slot() : cancellation_slot());
919 Объявляет — cancellation_state cancel_state(proxy_slot);
921 Вызывает (dispatch)(executor_, spawned_thread_resumer( default_spawned_thread_type::spawn( spawn_entry_point<Executor, function_type, handler_type>( executor_, static_cast<F&&>(f), static_cast<Handler&&>(handler)), proxy_slot, cancel_state)))
```

<a id="sym-1617785"></a>

## boost::asio::detail::initiate_spawn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 933 · function

```
void boost::asio::detail::initiate_spawn::operator ()(Handler && handler,allocator_arg_t,StackAllocator && stack_allocator,F && f) const
```

AST · строки 933–964

```
937 Операция — typedef decay_t<Handler> handler_type;
938 Операция — typedef decay_t<F> function_type;
939 Операция — typedef spawn_cancellation_handler< handler_type, Executor> cancel_handler_type;
942 Объявляет — associated_cancellation_slot_t<handler_type> slot = boost::asio::get_associated_cancellation_slot(handler);
945 Объявляет — cancel_handler_type* cancel_handler = slot.is_connected() ? &slot.template emplace<cancel_handler_type>(handler, executor_) : 0;
949 Объявляет — cancellation_slot proxy_slot( cancel_handler ? cancel_handler->slot() : cancellation_slot());
954 Объявляет — cancellation_state cancel_state(proxy_slot);
956 Вызывает (dispatch)(executor_, spawned_thread_resumer( spawned_fiber_thread::spawn(allocator_arg_t(), static_cast<StackAllocator&&>(stack_allocator), spawn_entry_point<Executor, function_type, handler_type>( executor_, static_cast<F&&>(f), static_cast<Handler&&>(handler)), proxy_slot, cancel_state)))
```

<a id="sym-1617786"></a>

## boost::asio::spawn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 977 · function

```
decltype(async_initiate<CompletionToken,typename detail::spawn_signature<result_of_t<F (basic_yield_context<Executor>)>>::type> (declval<detail::initiate_spawn<Executor>> (),token,static_cast<F &&> (function))) boost::asio::spawn(const Executor & ex,F && function,CompletionToken && token,constraint_t<is_executor<Executor>::value||execution::is_executor<Executor>::value>)
```

AST · строки 977–993

```
988 Возвращает async_initiate<CompletionToken, typename detail::spawn_signature< result_of_t<F(basic_yield_context<Executor>)>>::type>( detail::initiate_spawn<Executor>(ex), token, static_cast<F&&>(function))
```

<a id="sym-1617787"></a>

## boost::asio::spawn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 999 · function

```
decltype(async_initiate<CompletionToken,typename detail::spawn_signature<result_of_t<F (basic_yield_context<typename ExecutionContext::executor_type>)>>::type> (declval<detail::initiate_spawn<typename ExecutionContext::executor_type>> (),token,static_cast<F &&> (function))) boost::asio::spawn(ExecutionContext & ctx,F && function,CompletionToken && token,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>)
```

AST · строки 999–1014

```
1012 Возвращает (spawn)(ctx.get_executor(), static_cast<F&&>(function), static_cast<CompletionToken&&>(token))
```

<a id="sym-1617788"></a>

## boost::asio::spawn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 1020 · function

```
decltype(async_initiate<CompletionToken,typename detail::spawn_signature<result_of_t<F (basic_yield_context<Executor>)>>::type> (declval<detail::initiate_spawn<Executor>> (),token,static_cast<F &&> (function))) boost::asio::spawn(const basic_yield_context<Executor> & ctx,F && function,CompletionToken && token,constraint_t<is_executor<Executor>::value||execution::is_executor<Executor>::value>)
```

AST · строки 1020–1034

```
1032 Возвращает (spawn)(ctx.get_executor(), static_cast<F&&>(function), static_cast<CompletionToken&&>(token))
```

<a id="sym-1617789"></a>

## boost::asio::spawn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 1042 · function

```
decltype(async_initiate<CompletionToken,typename detail::spawn_signature<result_of_t<F (basic_yield_context<Executor>)>>::type> (declval<detail::initiate_spawn<Executor>> (),token,allocator_arg_t (),static_cast<StackAllocator &&> (stack_allocator),static_cast<F &&> (function))) boost::asio::spawn(const Executor & ex,allocator_arg_t,StackAllocator && stack_allocator,F && function,CompletionToken && token,constraint_t<is_executor<Executor>::value||execution::is_executor<Executor>::value>)
```

AST · строки 1042–1062

```
1056 Возвращает async_initiate<CompletionToken, typename detail::spawn_signature< result_of_t<F(basic_yield_context<Executor>)>>::type>( detail::initiate_spawn<Executor>(ex), token, allocator_arg_t(), static_cast<StackAllocator&&>(stack_allocator), static_cast<F&&>(function))
```

<a id="sym-1617790"></a>

## boost::asio::spawn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 1068 · function

```
decltype(async_initiate<CompletionToken,typename detail::spawn_signature<result_of_t<F (basic_yield_context<typename ExecutionContext::executor_type>)>>::type> (declval<detail::initiate_spawn<typename ExecutionContext::executor_type>> (),token,allocator_arg_t (),static_cast<StackAllocator &&> (stack_allocator),static_cast<F &&> (function))) boost::asio::spawn(ExecutionContext & ctx,allocator_arg_t,StackAllocator && stack_allocator,F && function,CompletionToken && token,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>)
```

AST · строки 1068–1087

```
1084 Возвращает (spawn)(ctx.get_executor(), allocator_arg_t(), static_cast<StackAllocator&&>(stack_allocator), static_cast<F&&>(function), static_cast<CompletionToken&&>(token))
```

<a id="sym-1617791"></a>

## boost::asio::spawn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/spawn.hpp, строка 1092 · function

```
decltype(async_initiate<CompletionToken,typename detail::spawn_signature<result_of_t<F (basic_yield_context<Executor>)>>::type> (declval<detail::initiate_spawn<Executor>> (),token,allocator_arg_t (),static_cast<StackAllocator &&> (stack_allocator),static_cast<F &&> (function))) boost::asio::spawn(const basic_yield_context<Executor> & ctx,allocator_arg_t,StackAllocator && stack_allocator,F && function,CompletionToken && token,constraint_t<is_executor<Executor>::value||execution::is_executor<Executor>::value>)
```

AST · строки 1092–1108

```
1105 Возвращает (spawn)(ctx.get_executor(), allocator_arg_t(), static_cast<StackAllocator&&>(stack_allocator), static_cast<F&&>(function), static_cast<CompletionToken&&>(token))
```

<a id="sym-1617792"></a>

## boost::asio::system_context::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/system_context.hpp, строка 26 · function

```
system_context::executor_type boost::asio::system_context::get_executor()
```

Возвращает результат system_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает system_executor()
```

<a id="sym-1617793"></a>

## boost::asio::system_context::thread_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/system_context.ipp, строка 30 · function

```
void boost::asio::system_context::thread_function::operator ()()
```

AST с фрагментами · строки 30–45

```
32 Ветка препроцессора — #if !defined(BOOST_ASIO_NO_EXCEPTIONS)
33   Защищённый блок — try
35     Операция — #endif// !defined(BOOST_ASIO_NO_EXCEPTIONS)
36     Объявляет — boost::system::error_code ec;
37     Вызывает scheduler_->run(ec)
38     Ветка препроцессора — #if !defined(BOOST_ASIO_NO_EXCEPTIONS)
40     Обработчик исключения — catch (...)
42       Вызывает std::terminate()
```

<a id="sym-1617794"></a>

## boost::asio::system_context::system_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/system_context.ipp, строка 48 · function

```
boost::asio::system_context::system_context()
```

AST · строки 48–57

```
49 Инициализирует — : scheduler_(add_scheduler(new detail::scheduler(*this, false)))
51 Вызывает scheduler_.work_started()
53 Объявляет — thread_function f = { &scheduler_ };
54 Записывает в num_threads_ значение detail::thread::hardware_concurrency() * 2
55 Записывает в num_threads_ значение num_threads_ ? num_threads_ : 2
56 Вызывает threads_.create_threads(f, num_threads_)
```

<a id="sym-1617795"></a>

## boost::asio::system_context::~system_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/system_context.ipp, строка 59 · function

```
boost::asio::system_context::~system_context()
```

AST · строки 59–64

```
61 Вызывает scheduler_.work_finished()
62 Вызывает scheduler_.stop()
63 Вызывает threads_.join()
```

<a id="sym-1617796"></a>

## boost::asio::system_context::stop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/system_context.ipp, строка 66 · function

```
void boost::asio::system_context::stop()
```

Передаёт управление scheduler_.stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает scheduler_.stop()
```

<a id="sym-1617797"></a>

## boost::asio::system_context::stopped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/system_context.ipp, строка 71 · function

```
bool boost::asio::system_context::stopped() const
```

Возвращает результат scheduler_.stopped без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает scheduler_.stopped()
```

<a id="sym-1617798"></a>

## boost::asio::system_context::join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/system_context.ipp, строка 76 · function

```
void boost::asio::system_context::join()
```

AST · строки 76–80

```
78 Вызывает scheduler_.work_finished()
79 Вызывает threads_.join()
```

<a id="sym-1617799"></a>

## boost::asio::system_context::add_scheduler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/system_context.ipp, строка 82 · function

```
detail::scheduler & boost::asio::system_context::add_scheduler(detail::scheduler * s)
```

Границы Ctags · строки 82–87

```
84 Объявляет — detail::scoped_ptr<detail::scheduler> scoped_impl(s);
85 Вызывает boost::asio::add_service<detail::scheduler>(*this, scoped_impl.get())
86 Возвращает *scoped_impl.release()
```

<a id="sym-1617800"></a>

## boost::asio::basic_system_executor::query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/system_executor.hpp, строка 30 · function

```
system_context & boost::asio::basic_system_executor::query(execution::context_t)
```

AST · строки 30–34

```
33 Возвращает detail::global<system_context>()
```

<a id="sym-1617801"></a>

## boost::asio::basic_system_executor::query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/system_executor.hpp, строка 38 · function

```
std::size_t boost::asio::basic_system_executor::query(execution::occupancy_t) const
```

AST · строки 38–42

```
41 Возвращает detail::global<system_context>().num_threads_
```

<a id="sym-1617802"></a>

## boost::asio::basic_system_executor::do_execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/system_executor.hpp, строка 47 · function

```
void boost::asio::basic_system_executor::do_execute(Function && f,execution::blocking_t::possibly_t) const
```

AST с фрагментами · строки 47–66

```
51 Объявляет — detail::non_const_lvalue<Function> f2(f);
53 Ветка препроцессора — #if !defined(BOOST_ASIO_NO_EXCEPTIONS)
54   Защищённый блок — try
56     Операция — #endif// !defined(BOOST_ASIO_NO_EXCEPTIONS)
57     Объявляет — detail::fenced_block b(detail::fenced_block::full);
58     Вызывает static_cast<decay_t<Function>&&>(f2.value)()
59     Ветка препроцессора — #if !defined(BOOST_ASIO_NO_EXCEPTIONS)
61     Обработчик исключения — catch (...)
63       Вызывает std::terminate()
```

<a id="sym-1617803"></a>

## boost::asio::basic_system_executor::do_execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/system_executor.hpp, строка 71 · function

```
void boost::asio::basic_system_executor::do_execute(Function && f,execution::blocking_t::always_t) const
```

AST с фрагментами · строки 71–90

```
75 Объявляет — detail::non_const_lvalue<Function> f2(f);
77 Ветка препроцессора — #if !defined(BOOST_ASIO_NO_EXCEPTIONS)
78   Защищённый блок — try
80     Операция — #endif// !defined(BOOST_ASIO_NO_EXCEPTIONS)
81     Объявляет — detail::fenced_block b(detail::fenced_block::full);
82     Вызывает static_cast<decay_t<Function>&&>(f2.value)()
83     Ветка препроцессора — #if !defined(BOOST_ASIO_NO_EXCEPTIONS)
85     Обработчик исключения — catch (...)
87       Вызывает std::terminate()
```

<a id="sym-1617804"></a>

## boost::asio::basic_system_executor::do_execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/system_executor.hpp, строка 94 · function

```
void boost::asio::basic_system_executor::do_execute(Function && f,execution::blocking_t::never_t) const
```

AST · строки 94–119

```
97 Объявляет — system_context& ctx = detail::global<system_context>();
100 Операция — typedef detail::executor_op<decay_t<Function>, Allocator> op;
101 Объявляет — typename op::ptr p = { detail::addressof(allocator_), op::ptr::allocate(allocator_), 0 };
103 Записывает в p.p значение new (p.v) op(static_cast<Function&&>(f), allocator_)
105 Если (is_same<Relationship, execution::relationship_t::continuation_t>::value)
107   Вызывает BOOST_ASIO_HANDLER_CREATION((ctx, *p.p, "system_executor", &ctx, 0, "execute(blk=never,rel=cont)"))
110 Иначе
112   Вызывает BOOST_ASIO_HANDLER_CREATION((ctx, *p.p, "system_executor", &ctx, 0, "execute(blk=never,rel=fork)"))
116 Вызывает ctx.scheduler_.post_immediate_completion(p.p, is_same<Relationship, execution::relationship_t::continuation_t>::value)
118 Записывает в p.v значение p.p = 0
```

<a id="sym-1617805"></a>

## boost::asio::basic_system_executor::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/system_executor.hpp, строка 124 · function

```
system_context & boost::asio::basic_system_executor::context() const
```

Границы Ctags · строки 124–127

```
126 Возвращает detail::global<system_context>()
```

<a id="sym-1617806"></a>

## boost::asio::basic_system_executor::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/system_executor.hpp, строка 131 · function

```
void boost::asio::basic_system_executor::dispatch(Function && f,const OtherAllocator &) const
```

AST · строки 131–135

```
134 Вызывает decay_t<Function>(static_cast<Function&&>(f))()
```

<a id="sym-1617807"></a>

## boost::asio::basic_system_executor::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/system_executor.hpp, строка 139 · function

```
void boost::asio::basic_system_executor::post(Function && f,const OtherAllocator & a) const
```

AST · строки 139–154

```
142 Объявляет — system_context& ctx = detail::global<system_context>();
145 Операция — typedef detail::executor_op<decay_t<Function>, OtherAllocator> op;
146 Объявляет — typename op::ptr p = { detail::addressof(a), op::ptr::allocate(a), 0 };
147 Записывает в p.p значение new (p.v) op(static_cast<Function&&>(f), a)
149 Вызывает BOOST_ASIO_HANDLER_CREATION((ctx, *p.p, "system_executor", &this->context(), 0, "post"))
152 Вызывает ctx.scheduler_.post_immediate_completion(p.p, false)
153 Записывает в p.v значение p.p = 0
```

<a id="sym-1617808"></a>

## boost::asio::basic_system_executor::defer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/system_executor.hpp, строка 158 · function

```
void boost::asio::basic_system_executor::defer(Function && f,const OtherAllocator & a) const
```

AST · строки 158–173

```
161 Объявляет — system_context& ctx = detail::global<system_context>();
164 Операция — typedef detail::executor_op<decay_t<Function>, OtherAllocator> op;
165 Объявляет — typename op::ptr p = { detail::addressof(a), op::ptr::allocate(a), 0 };
166 Записывает в p.p значение new (p.v) op(static_cast<Function&&>(f), a)
168 Вызывает BOOST_ASIO_HANDLER_CREATION((ctx, *p.p, "system_executor", &this->context(), 0, "defer"))
171 Вызывает ctx.scheduler_.post_immediate_completion(p.p, true)
172 Записывает в p.v значение p.p = 0
```

<a id="sym-1617809"></a>

## boost::asio::thread_pool::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/thread_pool.hpp, строка 31 · function

```
thread_pool::executor_type boost::asio::thread_pool::get_executor()
```

Возвращает результат executor_type с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает executor_type(*this)
```

<a id="sym-1617810"></a>

## boost::asio::thread_pool::executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/thread_pool.hpp, строка 37 · function

```
thread_pool::executor_type boost::asio::thread_pool::executor()
```

Возвращает результат executor_type с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает executor_type(*this)
```

<a id="sym-1617811"></a>

## boost::asio::thread_pool::basic_executor_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/thread_pool.hpp, строка 44 · function

```
thread_pool::basic_executor_type<Allocator,Bits> & boost::asio::thread_pool::basic_executor_type::operator =(const basic_executor_type & other)
```

Границы Ctags · строки 44–62

```
47 Если (this != &other)
49   Объявляет — thread_pool* old_thread_pool = pool_;
50   Записывает в pool_ значение other.pool_
51   Записывает в allocator_ значение other.allocator_
52   Записывает в bits_ значение other.bits_
53   Если (Bits & outstanding_work_tracked)
55     Если (pool_)
56       Вызывает pool_->scheduler_.work_started()
57     Если (old_thread_pool)
58       Вызывает old_thread_pool->scheduler_.work_finished()
61 Возвращает *this
```

<a id="sym-1617812"></a>

## boost::asio::thread_pool::basic_executor_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/thread_pool.hpp, строка 66 · function

```
thread_pool::basic_executor_type<Allocator,Bits> & boost::asio::thread_pool::basic_executor_type::operator =(basic_executor_type && other)
```

Границы Ctags · строки 66–83

```
69 Если (this != &other)
71   Объявляет — thread_pool* old_thread_pool = pool_;
72   Записывает в pool_ значение other.pool_
73   Записывает в allocator_ значение std::move(other.allocator_)
74   Записывает в bits_ значение other.bits_
75   Если (Bits & outstanding_work_tracked)
77     Записывает в other.pool_ значение 0
78     Если (old_thread_pool)
79       Вызывает old_thread_pool->scheduler_.work_finished()
82 Возвращает *this
```

<a id="sym-1617813"></a>

## boost::asio::thread_pool::basic_executor_type::running_in_this_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/thread_pool.hpp, строка 87 · function

```
bool boost::asio::thread_pool::basic_executor_type::running_in_this_thread() const
```

Возвращает результат pool_->scheduler_.can_dispatch без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 87–90

```
89 Возвращает pool_->scheduler_.can_dispatch()
```

<a id="sym-1617814"></a>

## boost::asio::thread_pool::basic_executor_type::do_execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/thread_pool.hpp, строка 95 · function

```
void boost::asio::thread_pool::basic_executor_type::do_execute(Function && f,false_type) const
```

Границы Ctags с фрагментами · строки 95–143

```
97 Операция — typedef decay_t<Function> function_type;
101 Если ((bits_ & blocking_never) == 0 && pool_->scheduler_.can_dispatch())
104   Объявляет — function_type tmp(static_cast<Function&&>(f));
106   Ветка препроцессора — #if !defined(BOOST_ASIO_NO_EXCEPTIONS)
107     Защищённый блок — try
109       Операция — #endif // !defined(BOOST_ASIO_NO_EXCEPTIONS)
110       Объявляет — detail::fenced_block b(detail::fenced_block::full);
111       Вызывает static_cast<function_type&&>(tmp)()
112       Завершает вызов без значения
113       Ветка препроцессора — #if !defined(BOOST_ASIO_NO_EXCEPTIONS)
115       Обработчик исключения — catch (...)
117         Вызывает pool_->scheduler_.capture_current_exception()
118         Завершает вызов без значения
124 Операция — typedef detail::executor_op<function_type, Allocator> op;
125 Объявляет — typename op::ptr p = { detail::addressof(allocator_), op::ptr::allocate(allocator_), 0 };
127 Записывает в p.p значение new (p.v) op(static_cast<Function&&>(f), allocator_)
129 Если ((bits_ & relationship_continuation) != 0)
131   Вызывает BOOST_ASIO_HANDLER_CREATION((*pool_, *p.p, "thread_pool", pool_, 0, "execute(blk=never,rel=cont)"))
134 Иначе
136   Вызывает BOOST_ASIO_HANDLER_CREATION((*pool_, *p.p, "thread_pool", pool_, 0, "execute(blk=never,rel=fork)"))
140 Вызывает pool_->scheduler_.post_immediate_completion(p.p, (bits_ & relationship_continuation) != 0)
142 Записывает в p.v значение p.p = 0
```

<a id="sym-1617815"></a>

## boost::asio::thread_pool::basic_executor_type::do_execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/thread_pool.hpp, строка 148 · function

```
void boost::asio::thread_pool::basic_executor_type::do_execute(Function && f,true_type) const
```

Границы Ctags с фрагментами · строки 148–181

```
151 Объявляет — detail::non_const_lvalue<Function> f2(f);
154 Если (pool_->scheduler_.can_dispatch())
156   Ветка препроцессора — #if !defined(BOOST_ASIO_NO_EXCEPTIONS)
157     Защищённый блок — try
159       Операция — #endif // !defined(BOOST_ASIO_NO_EXCEPTIONS)
160       Объявляет — detail::fenced_block b(detail::fenced_block::full);
161       Вызывает static_cast<decay_t<Function>&&>(f2.value)()
162       Завершает вызов без значения
163       Ветка препроцессора — #if !defined(BOOST_ASIO_NO_EXCEPTIONS)
165       Обработчик исключения — catch (...)
167         Вызывает std::terminate()
173 Операция — typedef decay_t<Function> function_type;
174 Объявляет — detail::blocking_executor_op<function_type> op(f2.value);
176 Вызывает BOOST_ASIO_HANDLER_CREATION((*pool_, op, "thread_pool", pool_, 0, "execute(blk=always)"))
179 Вызывает pool_->scheduler_.post_immediate_completion(&op, false)
180 Вызывает op.wait()
```

<a id="sym-1617816"></a>

## boost::asio::thread_pool::basic_executor_type::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/thread_pool.hpp, строка 186 · function

```
thread_pool & boost::asio::thread_pool::basic_executor_type::context() const
```

AST · строки 186–189

```
188 Возвращает *pool_
```

<a id="sym-1617817"></a>

## boost::asio::thread_pool::basic_executor_type::on_work_started

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/thread_pool.hpp, строка 193 · function

```
void boost::asio::thread_pool::basic_executor_type::on_work_started() const
```

Передаёт управление pool_->scheduler_.work_started без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 193–196

```
195 Вызывает pool_->scheduler_.work_started()
```

<a id="sym-1617818"></a>

## boost::asio::thread_pool::basic_executor_type::on_work_finished

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/thread_pool.hpp, строка 200 · function

```
void boost::asio::thread_pool::basic_executor_type::on_work_finished() const
```

Передаёт управление pool_->scheduler_.work_finished без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 200–203

```
202 Вызывает pool_->scheduler_.work_finished()
```

<a id="sym-1617819"></a>

## boost::asio::thread_pool::basic_executor_type::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/thread_pool.hpp, строка 207 · function

```
void boost::asio::thread_pool::basic_executor_type::dispatch(Function && f,const OtherAllocator & a) const
```

Границы Ctags · строки 207–233

```
210 Операция — typedef decay_t<Function> function_type;
213 Если (pool_->scheduler_.can_dispatch())
216   Объявляет — function_type tmp(static_cast<Function&&>(f));
218   Объявляет — detail::fenced_block b(detail::fenced_block::full);
219   Вызывает static_cast<function_type&&>(tmp)()
220   Завершает вызов без значения
224 Операция — typedef detail::executor_op<function_type, OtherAllocator> op;
225 Объявляет — typename op::ptr p = { detail::addressof(a), op::ptr::allocate(a), 0 };
226 Записывает в p.p значение new (p.v) op(static_cast<Function&&>(f), a)
228 Вызывает BOOST_ASIO_HANDLER_CREATION((*pool_, *p.p, "thread_pool", pool_, 0, "dispatch"))
231 Вызывает pool_->scheduler_.post_immediate_completion(p.p, false)
232 Записывает в p.v значение p.p = 0
```

<a id="sym-1617820"></a>

## boost::asio::thread_pool::basic_executor_type::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/thread_pool.hpp, строка 237 · function

```
void boost::asio::thread_pool::basic_executor_type::post(Function && f,const OtherAllocator & a) const
```

Границы Ctags · строки 237–252

```
240 Операция — typedef decay_t<Function> function_type;
243 Операция — typedef detail::executor_op<function_type, OtherAllocator> op;
244 Объявляет — typename op::ptr p = { detail::addressof(a), op::ptr::allocate(a), 0 };
245 Записывает в p.p значение new (p.v) op(static_cast<Function&&>(f), a)
247 Вызывает BOOST_ASIO_HANDLER_CREATION((*pool_, *p.p, "thread_pool", pool_, 0, "post"))
250 Вызывает pool_->scheduler_.post_immediate_completion(p.p, false)
251 Записывает в p.v значение p.p = 0
```

<a id="sym-1617821"></a>

## boost::asio::thread_pool::basic_executor_type::defer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/thread_pool.hpp, строка 256 · function

```
void boost::asio::thread_pool::basic_executor_type::defer(Function && f,const OtherAllocator & a) const
```

Границы Ctags · строки 256–271

```
259 Операция — typedef decay_t<Function> function_type;
262 Операция — typedef detail::executor_op<function_type, OtherAllocator> op;
263 Объявляет — typename op::ptr p = { detail::addressof(a), op::ptr::allocate(a), 0 };
264 Записывает в p.p значение new (p.v) op(static_cast<Function&&>(f), a)
266 Вызывает BOOST_ASIO_HANDLER_CREATION((*pool_, *p.p, "thread_pool", pool_, 0, "defer"))
269 Вызывает pool_->scheduler_.post_immediate_completion(p.p, true)
270 Записывает в p.v значение p.p = 0
```

<a id="sym-1617822"></a>

## boost::asio::thread_pool::thread_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/thread_pool.ipp, строка 32 · function

```
void boost::asio::thread_pool::thread_function::operator ()()
```

AST с фрагментами · строки 32–47

```
34 Ветка препроцессора — #if !defined(BOOST_ASIO_NO_EXCEPTIONS)
35   Защищённый блок — try
37     Операция — #endif// !defined(BOOST_ASIO_NO_EXCEPTIONS)
38     Объявляет — boost::system::error_code ec;
39     Вызывает scheduler_->run(ec)
40     Ветка препроцессора — #if !defined(BOOST_ASIO_NO_EXCEPTIONS)
42     Обработчик исключения — catch (...)
44       Вызывает std::terminate()
```

<a id="sym-1617823"></a>

## boost::asio::detail::default_thread_pool_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/thread_pool.ipp, строка 53 · function

```
long boost::asio::detail::default_thread_pool_size()
```

AST · строки 53–58

```
55 Объявляет — std::size_t num_threads = thread::hardware_concurrency() * 2;
56 Записывает в num_threads значение num_threads == 0 ? 2 : num_threads
57 Возвращает static_cast<long>(num_threads)
```

<a id="sym-1617824"></a>

## boost::asio::thread_pool::thread_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/thread_pool.ipp, строка 62 · function

```
boost::asio::thread_pool::thread_pool()
```

AST · строки 62–71

```
63 Инициализирует — : scheduler_(add_scheduler(new detail::scheduler(*this, false))), num_threads_(detail::default_thread_pool_size()), joinable_(true)
67 Вызывает scheduler_.work_started()
69 Объявляет — thread_function f = { &scheduler_ };
70 Вызывает threads_.create_threads(f, static_cast<std::size_t>(num_threads_))
```

<a id="sym-1617825"></a>

## boost::asio::detail::clamp_thread_pool_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/thread_pool.ipp, строка 76 · function

```
long boost::asio::detail::clamp_thread_pool_size(std::size_t n)
```

AST · строки 76–84

```
78 Если (n > 0x7FFFFFFF)
80   Объявляет — std::out_of_range ex("thread pool size");
81   Вызывает boost::asio::detail::throw_exception(ex)
83 Возвращает static_cast<long>(n & 0x7FFFFFFF)
```

<a id="sym-1617826"></a>

## boost::asio::thread_pool::thread_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/thread_pool.ipp, строка 88 · function

```
boost::asio::thread_pool::thread_pool(std::size_t num_threads)
```

AST · строки 88–98

```
89 Инициализирует — : execution_context(config_from_concurrency_hint(num_threads == 1 ? 1 : 0)), scheduler_(add_scheduler(new detail::scheduler(*this, false))), num_threads_(detail::clamp_thread_pool_size(num_threads)), joinable_(true)
94 Вызывает scheduler_.work_started()
96 Объявляет — thread_function f = { &scheduler_ };
97 Вызывает threads_.create_threads(f, static_cast<std::size_t>(num_threads_))
```

<a id="sym-1617827"></a>

## boost::asio::thread_pool::thread_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/thread_pool.ipp, строка 100 · function

```
boost::asio::thread_pool::thread_pool(std::size_t num_threads,const execution_context::service_maker & initial_services)
```

AST · строки 100–111

```
102 Инициализирует — : execution_context(initial_services), scheduler_(add_scheduler(new detail::scheduler(*this, false))), num_threads_(detail::clamp_thread_pool_size(num_threads)), joinable_(true)
107 Вызывает scheduler_.work_started()
109 Объявляет — thread_function f = { &scheduler_ };
110 Вызывает threads_.create_threads(f, static_cast<std::size_t>(num_threads_))
```

<a id="sym-1617828"></a>

## boost::asio::thread_pool::~thread_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/thread_pool.ipp, строка 113 · function

```
boost::asio::thread_pool::~thread_pool()
```

AST · строки 113–118

```
115 Вызывает stop()
116 Вызывает join()
117 Вызывает shutdown()
```

<a id="sym-1617829"></a>

## boost::asio::thread_pool::stop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/thread_pool.ipp, строка 120 · function

```
void boost::asio::thread_pool::stop()
```

Передаёт управление scheduler_.stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает scheduler_.stop()
```

<a id="sym-1617830"></a>

## boost::asio::thread_pool::attach

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/thread_pool.ipp, строка 125 · function

```
void boost::asio::thread_pool::attach()
```

AST · строки 125–130

```
127 Операция — ++num_threads_
128 Объявляет — thread_function f = { &scheduler_ };
129 Вызывает f()
```

<a id="sym-1617831"></a>

## boost::asio::thread_pool::join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/thread_pool.ipp, строка 132 · function

```
void boost::asio::thread_pool::join()
```

AST · строки 132–140

```
134 Если (joinable_)
136   Записывает в joinable_ значение false
137   Вызывает scheduler_.work_finished()
138   Вызывает threads_.join()
```

<a id="sym-1617832"></a>

## boost::asio::thread_pool::add_scheduler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/thread_pool.ipp, строка 142 · function

```
detail::scheduler & boost::asio::thread_pool::add_scheduler(detail::scheduler * s)
```

Границы Ctags · строки 142–147

```
144 Объявляет — detail::scoped_ptr<detail::scheduler> scoped_impl(s);
145 Вызывает boost::asio::add_service<detail::scheduler>(*this, scoped_impl.get())
146 Возвращает *scoped_impl.release()
```

<a id="sym-1617833"></a>

## boost::asio::thread_pool::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/thread_pool.ipp, строка 149 · function

```
void boost::asio::thread_pool::wait()
```

Передаёт управление join без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 149–152

```
151 Вызывает join()
```

<a id="sym-1617834"></a>

## boost::asio::detail::awaitable_handler_base::awaitable_handler_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_awaitable.hpp, строка 38 · function

```
boost::asio::detail::awaitable_handler_base::awaitable_handler_base(awaitable<awaitable_thread_entry_point,Executor> a,const Executor & ex,cancellation_slot pcs,cancellation_state cs)
```

AST · строки 38–42

```
40 Инициализирует — : awaitable_thread<Executor>(std::move(a), ex, pcs, cs)
41 Пустое тело функции.
```

<a id="sym-1617835"></a>

## boost::asio::detail::awaitable_handler_base::awaitable_handler_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_awaitable.hpp, строка 45 · function

```
boost::asio::detail::awaitable_handler_base::awaitable_handler_base(awaitable_thread<Executor> * h)
```

AST · строки 45–48

```
46 Инициализирует — : awaitable_thread<Executor>(std::move(*h))
47 Пустое тело функции.
```

<a id="sym-1617836"></a>

## boost::asio::detail::awaitable_handler_base::frame

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_awaitable.hpp, строка 51 · function

```
awaitable_frame<T,Executor> * boost::asio::detail::awaitable_handler_base::frame()
```

AST · строки 51–55

```
53 Возвращает static_cast<awaitable_frame<T, Executor>*>( this->entry_point()->top_of_stack_)
```

<a id="sym-1617837"></a>

## boost::asio::detail::awaitable_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_awaitable.hpp, строка 68 · function

```
void boost::asio::detail::awaitable_handler::operator ()()
```

AST · строки 68–75

```
70 Вызывает this->frame()->attach_thread(this)
71 Вызывает this->frame()->return_void()
72 Вызывает this->frame()->clear_cancellation_slot()
73 Вызывает this->frame()->pop_frame()
74 Вызывает this->pump()
```

<a id="sym-1617838"></a>

## boost::asio::detail::awaitable_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_awaitable.hpp, строка 89 · function

```
void boost::asio::detail::awaitable_handler::operator ()(Arg && arg)
```

AST · строки 89–104

```
91 Вызывает this->frame()->attach_thread(this)
92 Если (is_disposition<T>::value)
94   Если (arg == no_error)
95     Вызывает this->frame()->return_void()
96   Иначе
97     Вызывает this->frame()->set_disposition(arg)
99 Иначе
100   Вызывает this->frame()->return_value(std::forward<Arg>(arg))
101 Вызывает this->frame()->clear_cancellation_slot()
102 Вызывает this->frame()->pop_frame()
103 Вызывает this->pump()
```

<a id="sym-1617839"></a>

## boost::asio::detail::awaitable_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_awaitable.hpp, строка 118 · function

```
void boost::asio::detail::awaitable_handler::operator ()(Arg0 && arg0,Arg1 && arg1)
```

AST · строки 118–136

```
120 Вызывает this->frame()->attach_thread(this)
121 Если (is_disposition<T0>::value)
123   Если (arg0 == no_error)
124     Вызывает this->frame()->return_value(std::forward<Arg1>(arg1))
125   Иначе
126     Вызывает this->frame()->set_disposition(std::forward<Arg0>(arg0))
128 Иначе
130   Вызывает this->frame()->return_values(std::forward<Arg0>(arg0), std::forward<Arg1>(arg1))
133 Вызывает this->frame()->clear_cancellation_slot()
134 Вызывает this->frame()->pop_frame()
135 Вызывает this->pump()
```

<a id="sym-1617840"></a>

## boost::asio::detail::awaitable_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_awaitable.hpp, строка 152 · function

```
void boost::asio::detail::awaitable_handler::operator ()(Arg0 && arg0,Args &&...args)
```

AST · строки 152–170

```
154 Вызывает this->frame()->attach_thread(this)
155 Если (is_disposition<T0>::value)
157   Если (arg0 == no_error)
158     Вызывает this->frame()->return_values(std::forward<Args>(args)...)
159   Иначе
160     Вызывает this->frame()->set_disposition(std::forward<Arg0>(arg0))
162 Иначе
164   Вызывает this->frame()->return_values(std::forward<Arg0>(arg0), std::forward<Args>(args)...)
167 Вызывает this->frame()->clear_cancellation_slot()
168 Вызывает this->frame()->pop_frame()
169 Вызывает this->pump()
```

<a id="sym-1617841"></a>

## boost::asio::dummy_return

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_awaitable.hpp, строка 179 · function

```
T boost::asio::dummy_return()
```

AST · строки 179–182

```
181 Возвращает std::move(*static_cast<T*>(nullptr))
```

<a id="sym-1617842"></a>

## boost::asio::dummy_return

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_awaitable.hpp, строка 185 · function

```
void boost::asio::dummy_return()
```

AST · строки 185–187

```
186 Пустое тело функции.
```

<a id="sym-1617843"></a>

## boost::asio::async_result::do_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_awaitable.hpp, строка 202 · function

```
handler_type * boost::asio::async_result::do_init(detail::awaitable_frame_base<Executor> * frame,Initiation & initiation,use_awaitable_t<Executor> u,InitArgs &...args)
```

AST · строки 202–211

```
206 Операция — (void)u
207 Вызывает BOOST_ASIO_HANDLER_LOCATION((u.file_name_, u.line_, u.function_name_))
208 Объявляет — handler_type handler(frame->detach_thread());
209 Вызывает std::move(initiation)(std::move(handler), std::move(args)...)
210 Возвращает nullptr
```

<a id="sym-1617844"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_awaitable.hpp, строка 214 · function

```
return_type boost::asio::async_result::initiate(Initiation initiation,use_awaitable_t<Executor> u,InitArgs...args)
```

AST · строки 214–226

```
217 Операция — co_await [&] (auto* frame) { return do_init(frame, initiation, u, args...); }
222 Цикл — for (;;)
223 Ветка препроцессора — #if defined(_MSC_VER)
224   Завершает корутину — co_return dummy_return<typename return_type::value_type>();
```

<a id="sym-1617845"></a>

## boost::asio::async_result::initiate::__anon509d5d720102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_awaitable.hpp, строка 218 · function

```
boost::asio::async_result::initiate::__anon509d5d720102(auto* frame)
```

Лямбда AST · строки 218–220

```
217 Захват лямбды — [&]
219 Возвращает do_init(frame, initiation, u, args...)
```

<a id="sym-1617846"></a>

## boost::asio::detail::promise_invoke_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 37 · function

```
void boost::asio::detail::promise_invoke_and_set(std::promise<T> & p,F & f,Args &&...args)
```

AST с фрагментами · строки 37–52

```
40 Ветка препроцессора — #if !defined(BOOST_ASIO_NO_EXCEPTIONS)
41   Фрагмент с неоднозначным синтаксисом — try
44 Вызывает p.set_value(f(static_cast<Args&&>(args)...))
46 Ветка препроцессора — #if !defined(BOOST_ASIO_NO_EXCEPTIONS)
47   Вложенное определение — catch (...)
```

<a id="sym-1617847"></a>

## boost::asio::detail::promise_invoke_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 55 · function

```
void boost::asio::detail::promise_invoke_and_set(std::promise<void> & p,F & f,Args &&...args)
```

AST с фрагментами · строки 55–71

```
58 Ветка препроцессора — #if !defined(BOOST_ASIO_NO_EXCEPTIONS)
59   Фрагмент с неоднозначным синтаксисом — try
62 Вызывает f(static_cast<Args&&>(args)...)
63 Вызывает p.set_value()
65 Ветка препроцессора — #if !defined(BOOST_ASIO_NO_EXCEPTIONS)
66   Вложенное определение — catch (...)
```

<a id="sym-1617848"></a>

## boost::asio::detail::promise_invoker::promise_invoker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 79 · function

```
boost::asio::detail::promise_invoker::promise_invoker(const shared_ptr<std::promise<T>> & p,F && f)
```

AST · строки 79–83

```
81 Инициализирует — : p_(p), f_(static_cast<F&&>(f))
82 Пустое тело функции.
```

<a id="sym-1617849"></a>

## boost::asio::detail::promise_invoker::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 85 · function

```
void boost::asio::detail::promise_invoker::operator ()()
```

AST с фрагментами · строки 85–99

```
87 Ветка препроцессора — #if !defined(BOOST_ASIO_NO_EXCEPTIONS)
88   Фрагмент с неоднозначным синтаксисом — try
91 Вызывает f_()
93 Ветка препроцессора — #if !defined(BOOST_ASIO_NO_EXCEPTIONS)
94   Вложенное определение — catch (...)
```

<a id="sym-1617850"></a>

## boost::asio::detail::promise_executor::promise_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 112 · function

```
boost::asio::detail::promise_executor::promise_executor(const shared_ptr<std::promise<T>> & p)
```

AST · строки 112–115

```
113 Инициализирует — : p_(p)
114 Пустое тело функции.
```

<a id="sym-1617851"></a>

## boost::asio::detail::promise_executor::query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 117 · function

```
execution_context & boost::asio::detail::promise_executor::query(execution::context_t) const
```

Границы Ctags · строки 117–120

```
119 Возвращает boost::asio::query(system_executor(), execution::context)
```

<a id="sym-1617852"></a>

## boost::asio::detail::promise_executor::query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 122 · function

```
Blocking boost::asio::detail::promise_executor::query(execution::blocking_t)
```

Возвращает результат Blocking без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает Blocking()
```

<a id="sym-1617853"></a>

## boost::asio::detail::promise_executor::require

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 128 · function

```
promise_executor<T,execution::blocking_t::possibly_t> boost::asio::detail::promise_executor::require(execution::blocking_t::possibly_t) const
```

AST · строки 128–131

```
130 Возвращает promise_executor<T, execution::blocking_t::possibly_t>(p_)
```

<a id="sym-1617854"></a>

## boost::asio::detail::promise_executor::require

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 134 · function

```
promise_executor<T,execution::blocking_t::never_t> boost::asio::detail::promise_executor::require(execution::blocking_t::never_t) const
```

AST · строки 134–137

```
136 Возвращает promise_executor<T, execution::blocking_t::never_t>(p_)
```

<a id="sym-1617855"></a>

## boost::asio::detail::promise_executor::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 140 · function

```
void boost::asio::detail::promise_executor::execute(F && f) const
```

AST · строки 140–144

```
142 Вызывает boost::asio::require(system_executor(), Blocking()).execute( promise_invoker<T, F>(p_, static_cast<F&&>(f)))
```

<a id="sym-1617856"></a>

## boost::asio::detail::promise_executor::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 147 · function

```
execution_context & boost::asio::detail::promise_executor::context() const
```

Границы Ctags · строки 147–150

```
149 Возвращает system_executor().context()
```

<a id="sym-1617857"></a>

## boost::asio::detail::promise_executor::on_work_started

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 152 · function

```
void boost::asio::detail::promise_executor::on_work_started() const
```

AST · строки 152–152

```
152 Пустое тело функции.
```

<a id="sym-1617858"></a>

## boost::asio::detail::promise_executor::on_work_finished

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 153 · function

```
void boost::asio::detail::promise_executor::on_work_finished() const
```

AST · строки 153–153

```
153 Пустое тело функции.
```

<a id="sym-1617859"></a>

## boost::asio::detail::promise_executor::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 156 · function

```
void boost::asio::detail::promise_executor::dispatch(F && f,const A &) const
```

AST · строки 156–159

```
158 Вызывает promise_invoker<T, F>(p_, static_cast<F&&>(f))()
```

<a id="sym-1617860"></a>

## boost::asio::detail::promise_executor::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 162 · function

```
void boost::asio::detail::promise_executor::post(F && f,const A & a) const
```

AST · строки 162–166

```
164 Вызывает system_executor().post( promise_invoker<T, F>(p_, static_cast<F&&>(f)), a)
```

<a id="sym-1617861"></a>

## boost::asio::detail::promise_executor::defer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 169 · function

```
void boost::asio::detail::promise_executor::defer(F && f,const A & a) const
```

AST · строки 169–173

```
171 Вызывает system_executor().defer( promise_invoker<T, F>(p_, static_cast<F&&>(f)), a)
```

<a id="sym-1617862"></a>

## boost::asio::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 176 · function

```
bool boost::asio::detail::operator ==(const promise_executor & a,const promise_executor & b)
```

Результат определяет оператор == для левого операнда a.p_ и правого операнда b.p_.

AST · строки 176–180

```
179 Возвращает a.p_ == b.p_
```

<a id="sym-1617863"></a>

## boost::asio::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 182 · function

```
bool boost::asio::detail::operator !=(const promise_executor & a,const promise_executor & b)
```

Результат определяет оператор != для левого операнда a.p_ и правого операнда b.p_.

AST · строки 182–186

```
185 Возвращает a.p_ != b.p_
```

<a id="sym-1617864"></a>

## boost::asio::detail::promise_creator::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 199 · function

```
executor_type boost::asio::detail::promise_creator::get_executor() const
```

Возвращает результат executor_type с аргументами p_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает executor_type(p_)
```

<a id="sym-1617865"></a>

## boost::asio::detail::promise_creator::get_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 206 · function

```
future_type boost::asio::detail::promise_creator::get_future()
```

Возвращает результат p_->get_future без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–209

```
208 Возвращает p_->get_future()
```

<a id="sym-1617866"></a>

## boost::asio::detail::promise_creator::create_promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 213 · function

```
void boost::asio::detail::promise_creator::create_promise(const Allocator & a)
```

AST с фрагментами · строки 213–217

```
215 Фрагмент с неоднозначным синтаксисом — BOOST_ASIO_REBIND_ALLOC(Allocator, char)
215 Вызывает b(a)
216 Записывает в p_ значение std::allocate_shared<std::promise<T>>(b, std::allocator_arg, b)
```

<a id="sym-1617867"></a>

## boost::asio::detail::promise_handler_0::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 227 · function

```
void boost::asio::detail::promise_handler_0::operator ()()
```

Передаёт управление this->p_->set_value без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 227–230

```
229 Вызывает this->p_->set_value()
```

<a id="sym-1617868"></a>

## boost::asio::detail::promise_handler_d_0::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 239 · function

```
void boost::asio::detail::promise_handler_d_0::operator ()(Disposition d)
```

AST · строки 239–250

```
241 Если (d != no_error)
243   Вызывает this->p_->set_exception( (to_exception_ptr)(static_cast<Disposition&&>(d)))
246 Иначе
248   Вызывает this->p_->set_value()
```

<a id="sym-1617869"></a>

## boost::asio::detail::promise_handler_1::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 260 · function

```
void boost::asio::detail::promise_handler_1::operator ()(Arg && arg)
```

AST · строки 260–263

```
262 Вызывает this->p_->set_value(static_cast<Arg&&>(arg))
```

<a id="sym-1617870"></a>

## boost::asio::detail::promise_handler_d_1::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 273 · function

```
void boost::asio::detail::promise_handler_d_1::operator ()(Disposition d,Arg && arg)
```

AST · строки 273–282

```
275 Если (d != no_error)
277   Вызывает this->p_->set_exception( (to_exception_ptr)(static_cast<Disposition&&>(d)))
280 Иначе
281   Вызывает this->p_->set_value(static_cast<Arg&&>(arg))
```

<a id="sym-1617871"></a>

## boost::asio::detail::promise_handler_n::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 292 · function

```
void boost::asio::detail::promise_handler_n::operator ()(Args &&...args)
```

AST · строки 292–297

```
294 Вызывает this->p_->set_value( std::forward_as_tuple( static_cast<Args&&>(args)...))
```

<a id="sym-1617872"></a>

## boost::asio::detail::promise_handler_d_n::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 307 · function

```
void boost::asio::detail::promise_handler_d_n::operator ()(Disposition d,Args &&...args)
```

AST · строки 307–320

```
309 Если (d != no_error)
311   Вызывает this->p_->set_exception( (to_exception_ptr)(static_cast<Disposition&&>(d)))
314 Иначе
316   Вызывает this->p_->set_value( std::forward_as_tuple( static_cast<Args&&>(args)...))
```

<a id="sym-1617873"></a>

## boost::asio::detail::promise_handler::promise_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 366 · function

```
boost::asio::detail::promise_handler::promise_handler(use_future_t<Allocator> u)
```

AST · строки 366–370

```
367 Инициализирует — : allocator_(u.get_allocator())
369 Вызывает this->create_promise(allocator_)
```

<a id="sym-1617874"></a>

## boost::asio::detail::promise_handler::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 372 · function

```
allocator_type boost::asio::detail::promise_handler::get_allocator() const
```

AST · строки 372–375

```
374 Возвращает allocator_
```

<a id="sym-1617875"></a>

## boost::asio::detail::promise_function_wrapper::promise_function_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 384 · function

```
boost::asio::detail::promise_function_wrapper::promise_function_wrapper(Function & f)
```

AST · строки 384–387

```
385 Инициализирует — : function_(static_cast<Function&&>(f))
386 Пустое тело функции.
```

<a id="sym-1617876"></a>

## boost::asio::detail::promise_function_wrapper::promise_function_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 389 · function

```
boost::asio::detail::promise_function_wrapper::promise_function_wrapper(const Function & f)
```

AST · строки 389–392

```
390 Инициализирует — : function_(f)
391 Пустое тело функции.
```

<a id="sym-1617877"></a>

## boost::asio::detail::promise_function_wrapper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 394 · function

```
void boost::asio::detail::promise_function_wrapper::operator ()()
```

Передаёт управление function_ без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 394–397

```
396 Вызывает function_()
```

<a id="sym-1617878"></a>

## boost::asio::detail::promise_async_result::promise_async_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 410 · function

```
boost::asio::detail::promise_async_result::promise_async_result(completion_handler_type & h)
```

AST · строки 410–413

```
411 Инициализирует — : future_(h.get_future())
412 Пустое тело функции.
```

<a id="sym-1617879"></a>

## boost::asio::detail::promise_async_result::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 415 · function

```
return_type boost::asio::detail::promise_async_result::get()
```

AST · строки 415–418

```
417 Возвращает static_cast<return_type&&>(future_)
```

<a id="sym-1617880"></a>

## boost::asio::detail::packaged_token::packaged_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 429 · function

```
boost::asio::detail::packaged_token::packaged_token(Function f,const Allocator & a)
```

AST · строки 429–433

```
430 Инициализирует — : function_(static_cast<Function&&>(f)), allocator_(a)
432 Пустое тело функции.
```

<a id="sym-1617881"></a>

## boost::asio::detail::packaged_handler::packaged_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 450 · function

```
boost::asio::detail::packaged_handler::packaged_handler(packaged_token<Function,Allocator> t)
```

AST · строки 450–455

```
451 Инициализирует — : function_(static_cast<Function&&>(t.function_)), allocator_(t.allocator_)
454 Вызывает this->create_promise(allocator_)
```

<a id="sym-1617882"></a>

## boost::asio::detail::packaged_handler::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 457 · function

```
allocator_type boost::asio::detail::packaged_handler::get_allocator() const
```

AST · строки 457–460

```
459 Возвращает allocator_
```

<a id="sym-1617883"></a>

## boost::asio::detail::packaged_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 463 · function

```
void boost::asio::detail::packaged_handler::operator ()(Args &&...args)
```

AST · строки 463–467

```
465 Вызывает (promise_invoke_and_set)(*this->p_, function_, static_cast<Args&&>(args)...)
```

<a id="sym-1617884"></a>

## boost::asio::detail::packaged_async_result::packaged_async_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 482 · function

```
boost::asio::detail::packaged_async_result::packaged_async_result(completion_handler_type & h)
```

AST · строки 482–485

```
483 Инициализирует — : future_(h.get_future())
484 Пустое тело функции.
```

<a id="sym-1617885"></a>

## boost::asio::detail::packaged_async_result::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 487 · function

```
return_type boost::asio::detail::packaged_async_result::get()
```

AST · строки 487–490

```
489 Возвращает static_cast<return_type&&>(future_)
```

<a id="sym-1617886"></a>

## boost::asio::use_future_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 500 · function

```
detail::packaged_token<decay_t<Function>,Allocator> boost::asio::use_future_t::operator ()(Function && f) const
```

AST · строки 500–504

```
502 Возвращает detail::packaged_token<decay_t<Function>, Allocator>( static_cast<Function&&>(f), allocator_)
```

<a id="sym-1617887"></a>

## boost::asio::async_result::async_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 514 · function

```
boost::asio::async_result::async_result(typename detail::promise_async_result<void (decay_t<Args>...),Allocator>::completion_handler_type & h)
```

AST · строки 514–520

```
517 Инициализирует — : detail::promise_async_result< void(decay_t<Args>...), Allocator>(h)
519 Пустое тело функции.
```

<a id="sym-1617888"></a>

## boost::asio::async_result::async_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 530 · function

```
boost::asio::async_result::async_result(typename detail::packaged_async_result<Function,Allocator,result_of_t<Function (Args...)>>::completion_handler_type & h)
```

AST · строки 530–536

```
533 Инициализирует — : detail::packaged_async_result<Function, Allocator, result_of_t<Function(Args...)>>(h)
535 Пустое тело функции.
```

<a id="sym-1617889"></a>

## boost::asio::traits::query_static_constexpr_member::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/use_future.hpp, строка 584 · function

```
result_type boost::asio::traits::query_static_constexpr_member::value()
```

Возвращает результат Blocking без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 584–587

```
586 Возвращает Blocking()
```

<a id="sym-1617890"></a>

## boost::asio::detail::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 41 · function

```
std::size_t boost::asio::detail::write(SyncWriteStream & s,const ConstBufferSequence & buffers,const ConstBufferIterator &,CompletionCondition completion_condition,boost::system::error_code & ec)
```

AST · строки 41–57

```
45 Записывает в ec значение boost::system::error_code()
46 Объявляет — boost::asio::detail::consuming_buffers<const_buffer, ConstBufferSequence, ConstBufferIterator> tmp(buffers);
48 Цикл с условием — while (!tmp.empty())
50   Если (std::size_t max_size = detail::adapt_completion_condition_result( completion_condition(ec, tmp.total_consumed())))
52     Вызывает tmp.consume(s.write_some(tmp.prepare(max_size), ec))
53   Иначе
54     Выходит из ближайшего цикла или switch — break;
56 Возвращает tmp.total_consumed()
```

<a id="sym-1617891"></a>

## boost::asio::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 62 · function

```
std::size_t boost::asio::write(SyncWriteStream & s,const ConstBufferSequence & buffers,CompletionCondition completion_condition,boost::system::error_code & ec,constraint_t<is_const_buffer_sequence<ConstBufferSequence>::value>,constraint_t<is_completion_condition<CompletionCondition>::value>)
```

AST · строки 62–74

```
71 Возвращает detail::write(s, buffers, boost::asio::buffer_sequence_begin(buffers), static_cast<CompletionCondition&&>(completion_condition), ec)
```

<a id="sym-1617892"></a>

## boost::asio::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 77 · function

```
std::size_t boost::asio::write(SyncWriteStream & s,const ConstBufferSequence & buffers,constraint_t<is_const_buffer_sequence<ConstBufferSequence>::value>)
```

AST · строки 77–86

```
82 Объявляет — boost::system::error_code ec;
83 Объявляет — std::size_t bytes_transferred = write(s, buffers, transfer_all(), ec);
84 Вызывает boost::asio::detail::throw_error(ec, "write")
85 Возвращает bytes_transferred
```

<a id="sym-1617893"></a>

## boost::asio::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 89 · function

```
std::size_t boost::asio::write(SyncWriteStream & s,const ConstBufferSequence & buffers,boost::system::error_code & ec,constraint_t<is_const_buffer_sequence<ConstBufferSequence>::value>)
```

AST · строки 89–96

```
95 Возвращает write(s, buffers, transfer_all(), ec)
```

<a id="sym-1617894"></a>

## boost::asio::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 100 · function

```
std::size_t boost::asio::write(SyncWriteStream & s,const ConstBufferSequence & buffers,CompletionCondition completion_condition,constraint_t<is_const_buffer_sequence<ConstBufferSequence>::value>,constraint_t<is_completion_condition<CompletionCondition>::value>)
```

AST · строки 100–114

```
109 Объявляет — boost::system::error_code ec;
110 Объявляет — std::size_t bytes_transferred = write(s, buffers, static_cast<CompletionCondition&&>(completion_condition), ec);
112 Вызывает boost::asio::detail::throw_error(ec, "write")
113 Возвращает bytes_transferred
```

<a id="sym-1617895"></a>

## boost::asio::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 120 · function

```
std::size_t boost::asio::write(SyncWriteStream & s,DynamicBuffer_v1 && buffers,CompletionCondition completion_condition,boost::system::error_code & ec,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>,constraint_t<is_completion_condition<CompletionCondition>::value>)
```

AST · строки 120–140

```
133 Объявляет — decay_t<DynamicBuffer_v1> b( static_cast<DynamicBuffer_v1&&>(buffers));
136 Объявляет — std::size_t bytes_transferred = write(s, b.data(), static_cast<CompletionCondition&&>(completion_condition), ec);
138 Вызывает b.consume(bytes_transferred)
139 Возвращает bytes_transferred
```

<a id="sym-1617896"></a>

## boost::asio::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 143 · function

```
std::size_t boost::asio::write(SyncWriteStream & s,DynamicBuffer_v1 && buffers,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>)
```

AST · строки 143–158

```
152 Объявляет — boost::system::error_code ec;
153 Объявляет — std::size_t bytes_transferred = write(s, static_cast<DynamicBuffer_v1&&>(buffers), transfer_all(), ec);
156 Вызывает boost::asio::detail::throw_error(ec, "write")
157 Возвращает bytes_transferred
```

<a id="sym-1617897"></a>

## boost::asio::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 161 · function

```
std::size_t boost::asio::write(SyncWriteStream & s,DynamicBuffer_v1 && buffers,boost::system::error_code & ec,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>)
```

AST · строки 161–173

```
171 Возвращает write(s, static_cast<DynamicBuffer_v1&&>(buffers), transfer_all(), ec)
```

<a id="sym-1617898"></a>

## boost::asio::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 177 · function

```
std::size_t boost::asio::write(SyncWriteStream & s,DynamicBuffer_v1 && buffers,CompletionCondition completion_condition,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>,constraint_t<is_completion_condition<CompletionCondition>::value>)
```

AST · строки 177–196

```
190 Объявляет — boost::system::error_code ec;
191 Объявляет — std::size_t bytes_transferred = write(s, static_cast<DynamicBuffer_v1&&>(buffers), static_cast<CompletionCondition&&>(completion_condition), ec);
194 Вызывает boost::asio::detail::throw_error(ec, "write")
195 Возвращает bytes_transferred
```

<a id="sym-1617899"></a>

## boost::asio::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 203 · function

```
std::size_t boost::asio::write(SyncWriteStream & s,boost::asio::basic_streambuf<Allocator> & b,CompletionCondition completion_condition,boost::system::error_code & ec,constraint_t<is_completion_condition<CompletionCondition>::value>)
```

AST · строки 203–212

```
210 Возвращает write(s, basic_streambuf_ref<Allocator>(b), static_cast<CompletionCondition&&>(completion_condition), ec)
```

<a id="sym-1617900"></a>

## boost::asio::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 215 · function

```
std::size_t boost::asio::write(SyncWriteStream & s,boost::asio::basic_streambuf<Allocator> & b)
```

AST · строки 215–219

```
218 Возвращает write(s, basic_streambuf_ref<Allocator>(b))
```

<a id="sym-1617901"></a>

## boost::asio::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 222 · function

```
std::size_t boost::asio::write(SyncWriteStream & s,boost::asio::basic_streambuf<Allocator> & b,boost::system::error_code & ec)
```

AST · строки 222–227

```
226 Возвращает write(s, basic_streambuf_ref<Allocator>(b), ec)
```

<a id="sym-1617902"></a>

## boost::asio::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 231 · function

```
std::size_t boost::asio::write(SyncWriteStream & s,boost::asio::basic_streambuf<Allocator> & b,CompletionCondition completion_condition,constraint_t<is_completion_condition<CompletionCondition>::value>)
```

AST · строки 231–240

```
238 Возвращает write(s, basic_streambuf_ref<Allocator>(b), static_cast<CompletionCondition&&>(completion_condition))
```

<a id="sym-1617903"></a>

## boost::asio::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 248 · function

```
std::size_t boost::asio::write(SyncWriteStream & s,DynamicBuffer_v2 buffers,CompletionCondition completion_condition,boost::system::error_code & ec,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>,constraint_t<is_completion_condition<CompletionCondition>::value>)
```

AST · строки 248–261

```
257 Объявляет — std::size_t bytes_transferred = write(s, buffers.data(0, buffers.size()), static_cast<CompletionCondition&&>(completion_condition), ec);
259 Вызывает buffers.consume(bytes_transferred)
260 Возвращает bytes_transferred
```

<a id="sym-1617904"></a>

## boost::asio::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 264 · function

```
std::size_t boost::asio::write(SyncWriteStream & s,DynamicBuffer_v2 buffers,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>)
```

AST · строки 264–275

```
269 Объявляет — boost::system::error_code ec;
270 Объявляет — std::size_t bytes_transferred = write(s, static_cast<DynamicBuffer_v2&&>(buffers), transfer_all(), ec);
273 Вызывает boost::asio::detail::throw_error(ec, "write")
274 Возвращает bytes_transferred
```

<a id="sym-1617905"></a>

## boost::asio::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 278 · function

```
std::size_t boost::asio::write(SyncWriteStream & s,DynamicBuffer_v2 buffers,boost::system::error_code & ec,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>)
```

AST · строки 278–286

```
284 Возвращает write(s, static_cast<DynamicBuffer_v2&&>(buffers), transfer_all(), ec)
```

<a id="sym-1617906"></a>

## boost::asio::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 290 · function

```
std::size_t boost::asio::write(SyncWriteStream & s,DynamicBuffer_v2 buffers,CompletionCondition completion_condition,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>,constraint_t<is_completion_condition<CompletionCondition>::value>)
```

AST · строки 290–305

```
299 Объявляет — boost::system::error_code ec;
300 Объявляет — std::size_t bytes_transferred = write(s, static_cast<DynamicBuffer_v2&&>(buffers), static_cast<CompletionCondition&&>(completion_condition), ec);
303 Вызывает boost::asio::detail::throw_error(ec, "write")
304 Возвращает bytes_transferred
```

<a id="sym-1617907"></a>

## boost::asio::detail::write_op::write_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 317 · function

```
boost::asio::detail::write_op::write_op(AsyncWriteStream & stream,const ConstBufferSequence & buffers,CompletionCondition & completion_condition,WriteHandler & handler)
```

AST · строки 317–327

```
319 Инициализирует — : base_from_cancellation_state<WriteHandler>( handler, enable_partial_cancellation()), base_from_completion_cond<CompletionCondition>(completion_condition), stream_(stream), buffers_(buffers), start_(0), handler_(static_cast<WriteHandler&&>(handler))
326 Пустое тело функции.
```

<a id="sym-1617908"></a>

## boost::asio::detail::write_op::write_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 329 · function

```
boost::asio::detail::write_op::write_op(const write_op & other)
```

AST · строки 329–337

```
330 Инициализирует — : base_from_cancellation_state<WriteHandler>(other), base_from_completion_cond<CompletionCondition>(other), stream_(other.stream_), buffers_(other.buffers_), start_(other.start_), handler_(other.handler_)
336 Пустое тело функции.
```

<a id="sym-1617909"></a>

## boost::asio::detail::write_op::write_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 339 · function

```
boost::asio::detail::write_op::write_op(write_op && other)
```

AST · строки 339–349

```
340 Инициализирует — : base_from_cancellation_state<WriteHandler>( static_cast<base_from_cancellation_state<WriteHandler>&&>(other)), base_from_completion_cond<CompletionCondition>( static_cast<base_from_completion_cond<CompletionCondition>&&>(other)), stream_(other.stream_), buffers_(static_cast<buffers_type&&>(other.buffers_)), start_(other.start_), handler_(static_cast<WriteHandler&&>(other.handler_))
348 Пустое тело функции.
```

<a id="sym-1617910"></a>

## boost::asio::detail::write_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 351 · function

```
void boost::asio::detail::write_op::operator ()(boost::system::error_code ec,std::size_t bytes_transferred,int start=0)
```

AST · строки 351–384

```
354 Объявляет — std::size_t max_size;
355 Выбор ветви — switch (start_ = start)
357   Ветка 1
358     Записывает в max_size значение this->check_for_completion(ec, buffers_.total_consumed())
359     Цикл — for (;;)
362       Вызывает BOOST_ASIO_HANDLER_LOCATION((__FILE__, __LINE__, "async_write"))
363       Вызывает stream_.async_write_some(buffers_.prepare(max_size), static_cast<write_op&&>(*this))
366       Завершает вызов без значения
366       Ветка default
367         Вызывает buffers_.consume(bytes_transferred)
368         Если ((!ec && bytes_transferred == 0) || buffers_.empty())
369           Выходит из ближайшего цикла или switch — break;
370         Записывает в max_size значение this->check_for_completion(ec, buffers_.total_consumed())
371         Если (max_size == 0)
372           Выходит из ближайшего цикла или switch — break;
373         Если (this->cancelled() != cancellation_type::none)
375           Записывает в ec значение error::operation_aborted
376           Выходит из ближайшего цикла или switch — break;
380     Вызывает static_cast<WriteHandler&&>(handler_)( static_cast<const boost::system::error_code&>(ec), static_cast<const std::size_t&>(buffers_.total_consumed()))
```

<a id="sym-1617911"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 399 · function

```
bool boost::asio::detail::asio_handler_is_continuation(write_op<AsyncWriteStream,ConstBufferSequence,ConstBufferIterator,CompletionCondition,WriteHandler> * this_handler)
```

AST · строки 399–406

```
403 Возвращает this_handler->start_ == 0 ? true : boost_asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-1617912"></a>

## boost::asio::detail::start_write_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 411 · function

```
void boost::asio::detail::start_write_op(AsyncWriteStream & stream,const ConstBufferSequence & buffers,const ConstBufferIterator &,CompletionCondition & completion_condition,WriteHandler & handler)
```

AST · строки 411–419

```
415 Вызывает detail::write_op<AsyncWriteStream, ConstBufferSequence, ConstBufferIterator, CompletionCondition, WriteHandler>( stream, buffers, completion_condition, handler)( boost::system::error_code(), 0, 1)
```

<a id="sym-1617913"></a>

## boost::asio::detail::initiate_async_write::initiate_async_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 427 · function

```
boost::asio::detail::initiate_async_write::initiate_async_write(AsyncWriteStream & stream)
```

AST · строки 427–430

```
428 Инициализирует — : stream_(stream)
429 Пустое тело функции.
```

<a id="sym-1617914"></a>

## boost::asio::detail::initiate_async_write::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 432 · function

```
executor_type boost::asio::detail::initiate_async_write::get_executor() const
```

Возвращает результат stream_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 432–435

```
434 Возвращает stream_.get_executor()
```

<a id="sym-1617915"></a>

## boost::asio::detail::initiate_async_write::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 439 · function

```
void boost::asio::detail::initiate_async_write::operator ()(WriteHandler && handler,const ConstBufferSequence & buffers,CompletionCondition && completion_cond) const
```

AST с фрагментами · строки 439–452

```
445 Вызывает BOOST_ASIO_WRITE_HANDLER_CHECK(WriteHandler, handler)
445 Операция — type_check
447 Объявляет — non_const_lvalue<WriteHandler> handler2(handler);
448 Объявляет — non_const_lvalue<CompletionCondition> completion_cond2(completion_cond);
449 Вызывает start_write_op(stream_, buffers, boost::asio::buffer_sequence_begin(buffers), completion_cond2.value, handler2.value)
```

<a id="sym-1617916"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 471 · function

```
Associator<WriteHandler,DefaultCandidate>::type boost::asio::associator::get(const detail::write_op<AsyncWriteStream,ConstBufferSequence,ConstBufferIterator,CompletionCondition,WriteHandler> & h)
```

AST · строки 471–476

```
475 Возвращает Associator<WriteHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1617917"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 478 · function

```
auto boost::asio::associator::get(const detail::write_op<AsyncWriteStream,ConstBufferSequence,ConstBufferIterator,CompletionCondition,WriteHandler> & h,const DefaultCandidate & c)
```

AST · строки 478–485

```
484 Возвращает Associator<WriteHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1617918"></a>

## boost::asio::detail::write_dynbuf_v1_op::write_dynbuf_v1_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 500 · function

```
boost::asio::detail::write_dynbuf_v1_op::write_dynbuf_v1_op(AsyncWriteStream & stream,BufferSequence && buffers,CompletionCondition & completion_condition,WriteHandler & handler)
```

AST · строки 500–509

```
503 Инициализирует — : stream_(stream), buffers_(static_cast<BufferSequence&&>(buffers)), completion_condition_( static_cast<CompletionCondition&&>(completion_condition)), handler_(static_cast<WriteHandler&&>(handler))
508 Пустое тело функции.
```

<a id="sym-1617919"></a>

## boost::asio::detail::write_dynbuf_v1_op::write_dynbuf_v1_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 511 · function

```
boost::asio::detail::write_dynbuf_v1_op::write_dynbuf_v1_op(const write_dynbuf_v1_op & other)
```

AST · строки 511–517

```
512 Инициализирует — : stream_(other.stream_), buffers_(other.buffers_), completion_condition_(other.completion_condition_), handler_(other.handler_)
516 Пустое тело функции.
```

<a id="sym-1617920"></a>

## boost::asio::detail::write_dynbuf_v1_op::write_dynbuf_v1_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 519 · function

```
boost::asio::detail::write_dynbuf_v1_op::write_dynbuf_v1_op(write_dynbuf_v1_op && other)
```

AST · строки 519–527

```
520 Инициализирует — : stream_(other.stream_), buffers_(static_cast<DynamicBuffer_v1&&>(other.buffers_)), completion_condition_( static_cast<CompletionCondition&&>( other.completion_condition_)), handler_(static_cast<WriteHandler&&>(other.handler_))
526 Пустое тело функции.
```

<a id="sym-1617921"></a>

## boost::asio::detail::write_dynbuf_v1_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 529 · function

```
void boost::asio::detail::write_dynbuf_v1_op::operator ()(const boost::system::error_code & ec,std::size_t bytes_transferred,int start=0)
```

AST · строки 529–543

```
532 Выбор ветви — switch (start)
534   Ветка 1
535     Вызывает async_write(stream_, buffers_.data(), static_cast<CompletionCondition&&>(completion_condition_), static_cast<write_dynbuf_v1_op&&>(*this))
538     Завершает вызов без значения
538   Ветка default
539     Вызывает buffers_.consume(bytes_transferred)
540     Вызывает static_cast<WriteHandler&&>(handler_)(ec, static_cast<const std::size_t&>(bytes_transferred))
```

<a id="sym-1617922"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 554 · function

```
bool boost::asio::detail::asio_handler_is_continuation(write_dynbuf_v1_op<AsyncWriteStream,DynamicBuffer_v1,CompletionCondition,WriteHandler> * this_handler)
```

Возвращает результат boost_asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 554–560

```
558 Возвращает boost_asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-1617923"></a>

## boost::asio::detail::initiate_async_write_dynbuf_v1::initiate_async_write_dynbuf_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 568 · function

```
boost::asio::detail::initiate_async_write_dynbuf_v1::initiate_async_write_dynbuf_v1(AsyncWriteStream & stream)
```

AST · строки 568–571

```
569 Инициализирует — : stream_(stream)
570 Пустое тело функции.
```

<a id="sym-1617924"></a>

## boost::asio::detail::initiate_async_write_dynbuf_v1::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 573 · function

```
executor_type boost::asio::detail::initiate_async_write_dynbuf_v1::get_executor() const
```

Возвращает результат stream_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 573–576

```
575 Возвращает stream_.get_executor()
```

<a id="sym-1617925"></a>

## boost::asio::detail::initiate_async_write_dynbuf_v1::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 580 · function

```
void boost::asio::detail::initiate_async_write_dynbuf_v1::operator ()(WriteHandler && handler,DynamicBuffer_v1 && buffers,CompletionCondition && completion_cond) const
```

AST с фрагментами · строки 580–596

```
586 Вызывает BOOST_ASIO_WRITE_HANDLER_CHECK(WriteHandler, handler)
586 Операция — type_check
588 Объявляет — non_const_lvalue<WriteHandler> handler2(handler);
589 Объявляет — non_const_lvalue<CompletionCondition> completion_cond2(completion_cond);
590 Вызывает write_dynbuf_v1_op<AsyncWriteStream, decay_t<DynamicBuffer_v1>, CompletionCondition, decay_t<WriteHandler>>( stream_, static_cast<DynamicBuffer_v1&&>(buffers), completion_cond2.value, handler2.value)( boost::system::error_code(), 0, 1)
```

<a id="sym-1617926"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 615 · function

```
Associator<WriteHandler,DefaultCandidate>::type boost::asio::associator::get(const detail::write_dynbuf_v1_op<AsyncWriteStream,DynamicBuffer_v1,CompletionCondition,WriteHandler> & h)
```

AST · строки 615–620

```
619 Возвращает Associator<WriteHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1617927"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 622 · function

```
auto boost::asio::associator::get(const detail::write_dynbuf_v1_op<AsyncWriteStream,DynamicBuffer_v1,CompletionCondition,WriteHandler> & h,const DefaultCandidate & c)
```

AST · строки 622–629

```
628 Возвращает Associator<WriteHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1617928"></a>

## boost::asio::detail::write_dynbuf_v2_op::write_dynbuf_v2_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 644 · function

```
boost::asio::detail::write_dynbuf_v2_op::write_dynbuf_v2_op(AsyncWriteStream & stream,BufferSequence && buffers,CompletionCondition & completion_condition,WriteHandler & handler)
```

AST · строки 644–653

```
647 Инициализирует — : stream_(stream), buffers_(static_cast<BufferSequence&&>(buffers)), completion_condition_( static_cast<CompletionCondition&&>(completion_condition)), handler_(static_cast<WriteHandler&&>(handler))
652 Пустое тело функции.
```

<a id="sym-1617929"></a>

## boost::asio::detail::write_dynbuf_v2_op::write_dynbuf_v2_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 655 · function

```
boost::asio::detail::write_dynbuf_v2_op::write_dynbuf_v2_op(const write_dynbuf_v2_op & other)
```

AST · строки 655–661

```
656 Инициализирует — : stream_(other.stream_), buffers_(other.buffers_), completion_condition_(other.completion_condition_), handler_(other.handler_)
660 Пустое тело функции.
```

<a id="sym-1617930"></a>

## boost::asio::detail::write_dynbuf_v2_op::write_dynbuf_v2_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 663 · function

```
boost::asio::detail::write_dynbuf_v2_op::write_dynbuf_v2_op(write_dynbuf_v2_op && other)
```

AST · строки 663–671

```
664 Инициализирует — : stream_(other.stream_), buffers_(static_cast<DynamicBuffer_v2&&>(other.buffers_)), completion_condition_( static_cast<CompletionCondition&&>( other.completion_condition_)), handler_(static_cast<WriteHandler&&>(other.handler_))
670 Пустое тело функции.
```

<a id="sym-1617931"></a>

## boost::asio::detail::write_dynbuf_v2_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 673 · function

```
void boost::asio::detail::write_dynbuf_v2_op::operator ()(const boost::system::error_code & ec,std::size_t bytes_transferred,int start=0)
```

AST · строки 673–687

```
676 Выбор ветви — switch (start)
678   Ветка 1
679     Вызывает async_write(stream_, buffers_.data(0, buffers_.size()), static_cast<CompletionCondition&&>(completion_condition_), static_cast<write_dynbuf_v2_op&&>(*this))
682     Завершает вызов без значения
682   Ветка default
683     Вызывает buffers_.consume(bytes_transferred)
684     Вызывает static_cast<WriteHandler&&>(handler_)(ec, static_cast<const std::size_t&>(bytes_transferred))
```

<a id="sym-1617932"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 698 · function

```
bool boost::asio::detail::asio_handler_is_continuation(write_dynbuf_v2_op<AsyncWriteStream,DynamicBuffer_v2,CompletionCondition,WriteHandler> * this_handler)
```

Возвращает результат boost_asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 698–704

```
702 Возвращает boost_asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-1617933"></a>

## boost::asio::detail::initiate_async_write_dynbuf_v2::initiate_async_write_dynbuf_v2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 712 · function

```
boost::asio::detail::initiate_async_write_dynbuf_v2::initiate_async_write_dynbuf_v2(AsyncWriteStream & stream)
```

AST · строки 712–715

```
713 Инициализирует — : stream_(stream)
714 Пустое тело функции.
```

<a id="sym-1617934"></a>

## boost::asio::detail::initiate_async_write_dynbuf_v2::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 717 · function

```
executor_type boost::asio::detail::initiate_async_write_dynbuf_v2::get_executor() const
```

Возвращает результат stream_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 717–720

```
719 Возвращает stream_.get_executor()
```

<a id="sym-1617935"></a>

## boost::asio::detail::initiate_async_write_dynbuf_v2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 724 · function

```
void boost::asio::detail::initiate_async_write_dynbuf_v2::operator ()(WriteHandler && handler,DynamicBuffer_v2 && buffers,CompletionCondition && completion_cond) const
```

AST с фрагментами · строки 724–739

```
730 Вызывает BOOST_ASIO_WRITE_HANDLER_CHECK(WriteHandler, handler)
730 Операция — type_check
732 Объявляет — non_const_lvalue<WriteHandler> handler2(handler);
733 Объявляет — non_const_lvalue<CompletionCondition> completion_cond2(completion_cond);
734 Вызывает write_dynbuf_v2_op<AsyncWriteStream, decay_t<DynamicBuffer_v2>, CompletionCondition, decay_t<WriteHandler>>( stream_, static_cast<DynamicBuffer_v2&&>(buffers), completion_cond2.value, handler2.value)( boost::system::error_code(), 0, 1)
```

<a id="sym-1617936"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 758 · function

```
Associator<WriteHandler,DefaultCandidate>::type boost::asio::associator::get(const detail::write_dynbuf_v2_op<AsyncWriteStream,DynamicBuffer_v2,CompletionCondition,WriteHandler> & h)
```

AST · строки 758–763

```
762 Возвращает Associator<WriteHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1617937"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write.hpp, строка 765 · function

```
auto boost::asio::associator::get(const detail::write_dynbuf_v2_op<AsyncWriteStream,DynamicBuffer_v2,CompletionCondition,WriteHandler> & h,const DefaultCandidate & c)
```

AST · строки 765–772

```
771 Возвращает Associator<WriteHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1617938"></a>

## boost::asio::detail::write_at_buffer_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write_at.hpp, строка 41 · function

```
std::size_t boost::asio::detail::write_at_buffer_sequence(SyncRandomAccessWriteDevice & d,uint64_t offset,const ConstBufferSequence & buffers,const ConstBufferIterator &,CompletionCondition completion_condition,boost::system::error_code & ec)
```

AST · строки 41–61

```
46 Записывает в ec значение boost::system::error_code()
47 Объявляет — boost::asio::detail::consuming_buffers<const_buffer, ConstBufferSequence, ConstBufferIterator> tmp(buffers);
49 Цикл с условием — while (!tmp.empty())
51   Если (std::size_t max_size = detail::adapt_completion_condition_result( completion_condition(ec, tmp.total_consumed())))
54     Вызывает tmp.consume(d.write_some_at(offset + tmp.total_consumed(), tmp.prepare(max_size), ec))
57   Иначе
58     Выходит из ближайшего цикла или switch — break;
60 Возвращает tmp.total_consumed()
```

<a id="sym-1617939"></a>

## boost::asio::write_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write_at.hpp, строка 66 · function

```
std::size_t boost::asio::write_at(SyncRandomAccessWriteDevice & d,uint64_t offset,const ConstBufferSequence & buffers,CompletionCondition completion_condition,boost::system::error_code & ec,constraint_t<is_completion_condition<CompletionCondition>::value>)
```

AST · строки 66–76

```
73 Возвращает detail::write_at_buffer_sequence(d, offset, buffers, boost::asio::buffer_sequence_begin(buffers), static_cast<CompletionCondition&&>(completion_condition), ec)
```

<a id="sym-1617940"></a>

## boost::asio::write_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write_at.hpp, строка 79 · function

```
std::size_t boost::asio::write_at(SyncRandomAccessWriteDevice & d,uint64_t offset,const ConstBufferSequence & buffers)
```

AST · строки 79–87

```
82 Объявляет — boost::system::error_code ec;
83 Объявляет — std::size_t bytes_transferred = write_at( d, offset, buffers, transfer_all(), ec);
85 Вызывает boost::asio::detail::throw_error(ec, "write_at")
86 Возвращает bytes_transferred
```

<a id="sym-1617941"></a>

## boost::asio::write_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write_at.hpp, строка 90 · function

```
std::size_t boost::asio::write_at(SyncRandomAccessWriteDevice & d,uint64_t offset,const ConstBufferSequence & buffers,boost::system::error_code & ec)
```

AST · строки 90–95

```
94 Возвращает write_at(d, offset, buffers, transfer_all(), ec)
```

<a id="sym-1617942"></a>

## boost::asio::write_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write_at.hpp, строка 99 · function

```
std::size_t boost::asio::write_at(SyncRandomAccessWriteDevice & d,uint64_t offset,const ConstBufferSequence & buffers,CompletionCondition completion_condition,constraint_t<is_completion_condition<CompletionCondition>::value>)
```

AST · строки 99–111

```
106 Объявляет — boost::system::error_code ec;
107 Объявляет — std::size_t bytes_transferred = write_at(d, offset, buffers, static_cast<CompletionCondition&&>(completion_condition), ec);
109 Вызывает boost::asio::detail::throw_error(ec, "write_at")
110 Возвращает bytes_transferred
```

<a id="sym-1617943"></a>

## boost::asio::write_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write_at.hpp, строка 118 · function

```
std::size_t boost::asio::write_at(SyncRandomAccessWriteDevice & d,uint64_t offset,boost::asio::basic_streambuf<Allocator> & b,CompletionCondition completion_condition,boost::system::error_code & ec,constraint_t<is_completion_condition<CompletionCondition>::value>)
```

AST · строки 118–129

```
125 Объявляет — std::size_t bytes_transferred = write_at(d, offset, b.data(), static_cast<CompletionCondition&&>(completion_condition), ec);
127 Вызывает b.consume(bytes_transferred)
128 Возвращает bytes_transferred
```

<a id="sym-1617944"></a>

## boost::asio::write_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write_at.hpp, строка 132 · function

```
std::size_t boost::asio::write_at(SyncRandomAccessWriteDevice & d,uint64_t offset,boost::asio::basic_streambuf<Allocator> & b)
```

AST · строки 132–139

```
135 Объявляет — boost::system::error_code ec;
136 Объявляет — std::size_t bytes_transferred = write_at(d, offset, b, transfer_all(), ec);
137 Вызывает boost::asio::detail::throw_error(ec, "write_at")
138 Возвращает bytes_transferred
```

<a id="sym-1617945"></a>

## boost::asio::write_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write_at.hpp, строка 142 · function

```
std::size_t boost::asio::write_at(SyncRandomAccessWriteDevice & d,uint64_t offset,boost::asio::basic_streambuf<Allocator> & b,boost::system::error_code & ec)
```

AST · строки 142–147

```
146 Возвращает write_at(d, offset, b, transfer_all(), ec)
```

<a id="sym-1617946"></a>

## boost::asio::write_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write_at.hpp, строка 151 · function

```
std::size_t boost::asio::write_at(SyncRandomAccessWriteDevice & d,uint64_t offset,boost::asio::basic_streambuf<Allocator> & b,CompletionCondition completion_condition,constraint_t<is_completion_condition<CompletionCondition>::value>)
```

AST · строки 151–163

```
158 Объявляет — boost::system::error_code ec;
159 Объявляет — std::size_t bytes_transferred = write_at(d, offset, b, static_cast<CompletionCondition&&>(completion_condition), ec);
161 Вызывает boost::asio::detail::throw_error(ec, "write_at")
162 Возвращает bytes_transferred
```

<a id="sym-1617947"></a>

## boost::asio::detail::write_at_op::write_at_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write_at.hpp, строка 178 · function

```
boost::asio::detail::write_at_op::write_at_op(AsyncRandomAccessWriteDevice & device,uint64_t offset,const ConstBufferSequence & buffers,CompletionCondition & completion_condition,WriteHandler & handler)
```

AST · строки 178–190

```
181 Инициализирует — : base_from_cancellation_state<WriteHandler>( handler, enable_partial_cancellation()), base_from_completion_cond<CompletionCondition>(completion_condition), device_(device), offset_(offset), buffers_(buffers), start_(0), handler_(static_cast<WriteHandler&&>(handler))
189 Пустое тело функции.
```

<a id="sym-1617948"></a>

## boost::asio::detail::write_at_op::write_at_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write_at.hpp, строка 192 · function

```
boost::asio::detail::write_at_op::write_at_op(const write_at_op & other)
```

AST · строки 192–201

```
193 Инициализирует — : base_from_cancellation_state<WriteHandler>(other), base_from_completion_cond<CompletionCondition>(other), device_(other.device_), offset_(other.offset_), buffers_(other.buffers_), start_(other.start_), handler_(other.handler_)
200 Пустое тело функции.
```

<a id="sym-1617949"></a>

## boost::asio::detail::write_at_op::write_at_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write_at.hpp, строка 203 · function

```
boost::asio::detail::write_at_op::write_at_op(write_at_op && other)
```

AST · строки 203–214

```
204 Инициализирует — : base_from_cancellation_state<WriteHandler>( static_cast<base_from_cancellation_state<WriteHandler>&&>(other)), base_from_completion_cond<CompletionCondition>( static_cast<base_from_completion_cond<CompletionCondition>&&>(other)), device_(other.device_), offset_(other.offset_), buffers_(static_cast<buffers_type&&>(other.buffers_)), start_(other.start_), handler_(static_cast<WriteHandler&&>(other.handler_))
213 Пустое тело функции.
```

<a id="sym-1617950"></a>

## boost::asio::detail::write_at_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write_at.hpp, строка 216 · function

```
void boost::asio::detail::write_at_op::operator ()(boost::system::error_code ec,std::size_t bytes_transferred,int start=0)
```

AST · строки 216–250

```
219 Объявляет — std::size_t max_size;
220 Выбор ветви — switch (start_ = start)
222   Ветка 1
223     Записывает в max_size значение this->check_for_completion(ec, buffers_.total_consumed())
224     Цикл — for (;;)
227       Вызывает BOOST_ASIO_HANDLER_LOCATION((__FILE__, __LINE__, "async_write_at"))
228       Вызывает device_.async_write_some_at( offset_ + buffers_.total_consumed(), buffers_.prepare(max_size), static_cast<write_at_op&&>(*this))
232       Завершает вызов без значения
232       Ветка default
233         Вызывает buffers_.consume(bytes_transferred)
234         Если ((!ec && bytes_transferred == 0) || buffers_.empty())
235           Выходит из ближайшего цикла или switch — break;
236         Записывает в max_size значение this->check_for_completion(ec, buffers_.total_consumed())
237         Если (max_size == 0)
238           Выходит из ближайшего цикла или switch — break;
239         Если (this->cancelled() != cancellation_type::none)
241           Записывает в ec значение boost::asio::error::operation_aborted
242           Выходит из ближайшего цикла или switch — break;
246     Вызывает static_cast<WriteHandler&&>(handler_)( static_cast<const boost::system::error_code&>(ec), static_cast<const std::size_t&>(buffers_.total_consumed()))
```

<a id="sym-1617951"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write_at.hpp, строка 266 · function

```
bool boost::asio::detail::asio_handler_is_continuation(write_at_op<AsyncRandomAccessWriteDevice,ConstBufferSequence,ConstBufferIterator,CompletionCondition,WriteHandler> * this_handler)
```

AST · строки 266–273

```
270 Возвращает this_handler->start_ == 0 ? true : boost_asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-1617952"></a>

## boost::asio::detail::start_write_at_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write_at.hpp, строка 278 · function

```
void boost::asio::detail::start_write_at_op(AsyncRandomAccessWriteDevice & d,uint64_t offset,const ConstBufferSequence & buffers,const ConstBufferIterator &,CompletionCondition & completion_condition,WriteHandler & handler)
```

AST · строки 278–287

```
283 Вызывает detail::write_at_op<AsyncRandomAccessWriteDevice, ConstBufferSequence, ConstBufferIterator, CompletionCondition, WriteHandler>( d, offset, buffers, completion_condition, handler)( boost::system::error_code(), 0, 1)
```

<a id="sym-1617953"></a>

## boost::asio::detail::initiate_async_write_at::initiate_async_write_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write_at.hpp, строка 295 · function

```
boost::asio::detail::initiate_async_write_at::initiate_async_write_at(AsyncRandomAccessWriteDevice & device)
```

AST · строки 295–298

```
296 Инициализирует — : device_(device)
297 Пустое тело функции.
```

<a id="sym-1617954"></a>

## boost::asio::detail::initiate_async_write_at::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write_at.hpp, строка 300 · function

```
executor_type boost::asio::detail::initiate_async_write_at::get_executor() const
```

Возвращает результат device_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–303

```
302 Возвращает device_.get_executor()
```

<a id="sym-1617955"></a>

## boost::asio::detail::initiate_async_write_at::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write_at.hpp, строка 307 · function

```
void boost::asio::detail::initiate_async_write_at::operator ()(WriteHandler && handler,uint64_t offset,const ConstBufferSequence & buffers,CompletionCondition && completion_cond) const
```

AST с фрагментами · строки 307–320

```
313 Вызывает BOOST_ASIO_WRITE_HANDLER_CHECK(WriteHandler, handler)
313 Операция — type_check
315 Объявляет — non_const_lvalue<WriteHandler> handler2(handler);
316 Объявляет — non_const_lvalue<CompletionCondition> completion_cond2(completion_cond);
317 Вызывает start_write_at_op(device_, offset, buffers, boost::asio::buffer_sequence_begin(buffers), completion_cond2.value, handler2.value)
```

<a id="sym-1617956"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write_at.hpp, строка 339 · function

```
Associator<WriteHandler,DefaultCandidate>::type boost::asio::associator::get(const detail::write_at_op<AsyncRandomAccessWriteDevice,ConstBufferSequence,ConstBufferIterator,CompletionCondition,WriteHandler> & h)
```

AST · строки 339–345

```
344 Возвращает Associator<WriteHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1617957"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write_at.hpp, строка 347 · function

```
auto boost::asio::associator::get(const detail::write_at_op<AsyncRandomAccessWriteDevice,ConstBufferSequence,ConstBufferIterator,CompletionCondition,WriteHandler> & h,const DefaultCandidate & c)
```

AST · строки 347–355

```
354 Возвращает Associator<WriteHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1617958"></a>

## boost::asio::detail::write_at_streambuf_op::write_at_streambuf_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write_at.hpp, строка 369 · function

```
boost::asio::detail::write_at_streambuf_op::write_at_streambuf_op(boost::asio::basic_streambuf<Allocator> & streambuf,WriteHandler & handler)
```

AST · строки 369–375

```
372 Инициализирует — : streambuf_(streambuf), handler_(static_cast<WriteHandler&&>(handler))
374 Пустое тело функции.
```

<a id="sym-1617959"></a>

## boost::asio::detail::write_at_streambuf_op::write_at_streambuf_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write_at.hpp, строка 377 · function

```
boost::asio::detail::write_at_streambuf_op::write_at_streambuf_op(const write_at_streambuf_op & other)
```

AST · строки 377–381

```
378 Инициализирует — : streambuf_(other.streambuf_), handler_(other.handler_)
380 Пустое тело функции.
```

<a id="sym-1617960"></a>

## boost::asio::detail::write_at_streambuf_op::write_at_streambuf_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write_at.hpp, строка 383 · function

```
boost::asio::detail::write_at_streambuf_op::write_at_streambuf_op(write_at_streambuf_op && other)
```

AST · строки 383–387

```
384 Инициализирует — : streambuf_(other.streambuf_), handler_(static_cast<WriteHandler&&>(other.handler_))
386 Пустое тело функции.
```

<a id="sym-1617961"></a>

## boost::asio::detail::write_at_streambuf_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write_at.hpp, строка 389 · function

```
void boost::asio::detail::write_at_streambuf_op::operator ()(const boost::system::error_code & ec,const std::size_t bytes_transferred)
```

AST · строки 389–394

```
392 Вызывает streambuf_.consume(bytes_transferred)
393 Вызывает static_cast<WriteHandler&&>(handler_)(ec, bytes_transferred)
```

<a id="sym-1617962"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write_at.hpp, строка 402 · function

```
bool boost::asio::detail::asio_handler_is_continuation(write_at_streambuf_op<Allocator,WriteHandler> * this_handler)
```

Возвращает результат boost_asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 402–407

```
405 Возвращает boost_asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-1617963"></a>

## boost::asio::detail::initiate_async_write_at_streambuf::initiate_async_write_at_streambuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write_at.hpp, строка 415 · function

```
boost::asio::detail::initiate_async_write_at_streambuf::initiate_async_write_at_streambuf(AsyncRandomAccessWriteDevice & device)
```

AST · строки 415–419

```
417 Инициализирует — : device_(device)
418 Пустое тело функции.
```

<a id="sym-1617964"></a>

## boost::asio::detail::initiate_async_write_at_streambuf::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write_at.hpp, строка 421 · function

```
executor_type boost::asio::detail::initiate_async_write_at_streambuf::get_executor() const
```

Возвращает результат device_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 421–424

```
423 Возвращает device_.get_executor()
```

<a id="sym-1617965"></a>

## boost::asio::detail::initiate_async_write_at_streambuf::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write_at.hpp, строка 428 · function

```
void boost::asio::detail::initiate_async_write_at_streambuf::operator ()(WriteHandler && handler,uint64_t offset,basic_streambuf<Allocator> * b,CompletionCondition && completion_condition) const
```

AST с фрагментами · строки 428–441

```
434 Вызывает BOOST_ASIO_WRITE_HANDLER_CHECK(WriteHandler, handler)
434 Операция — type_check
436 Объявляет — non_const_lvalue<WriteHandler> handler2(handler);
437 Вызывает async_write_at(device_, offset, b->data(), static_cast<CompletionCondition&&>(completion_condition), write_at_streambuf_op<Allocator, decay_t<WriteHandler>>( *b, handler2.value))
```

<a id="sym-1617966"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write_at.hpp, строка 457 · function

```
Associator<WriteHandler,DefaultCandidate>::type boost::asio::associator::get(const detail::write_at_streambuf_op<Executor,WriteHandler> & h)
```

AST · строки 457–461

```
460 Возвращает Associator<WriteHandler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1617967"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/impl/write_at.hpp, строка 463 · function

```
auto boost::asio::associator::get(const detail::write_at_streambuf_op<Executor,WriteHandler> & h,const DefaultCandidate & c)
```

AST · строки 463–469

```
468 Возвращает Associator<WriteHandler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1617968"></a>

## boost::asio::io_context::io_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 223 · prototype

```
BOOST_ASIO_DECL boost::asio::io_context::io_context()
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1617969"></a>

## boost::asio::io_context::io_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 232 · prototype

```
BOOST_ASIO_DECL boost::asio::io_context::io_context(int concurrency_hint)
```

Комментарий исходника

```
Construct with a hint about the required level of concurrency.

@param concurrency_hint A suggestion to the implementation on how many
threads it should allow to run simultaneously.
```

<a id="sym-1617970"></a>

## boost::asio::io_context::io_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 242 · prototype

```
BOOST_ASIO_DECL boost::asio::io_context::io_context(const execution_context::service_maker & initial_services)
```

Комментарий исходника

```
Construct with a service maker, to create an initial set of services that
will be installed into the execution context at construction time.

@param initial_services Used to create the initial services. The @c make
function will be called once at the end of execution_context construction.
```

<a id="sym-1617971"></a>

## boost::asio::io_context::~io_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 277 · prototype

```
BOOST_ASIO_DECL boost::asio::io_context::~io_context()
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

<a id="sym-1617972"></a>

## boost::asio::io_context::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 280 · prototype

```
executor_type boost::asio::io_context::get_executor()
```

[Разбор связанной реализации](symbols-1618.md#sym-1617454)

Комментарий исходника

```
Obtains the executor associated with the io_context.
```

<a id="sym-1617973"></a>

## boost::asio::io_context::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 307 · prototype

```
BOOST_ASIO_DECL count_type boost::asio::io_context::run()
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
the caller's responsibility to avoid this.

The poll() function may also be used to dispatch ready handlers, but
without blocking.
```

<a id="sym-1617974"></a>

## boost::asio::io_context::run_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 321 · prototype

```
std::size_t boost::asio::io_context::run_for(const chrono::duration<Rep,Period> & rel_time)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617455)

Комментарий исходника

```
The run_for() function blocks until all work has finished and there are no
more handlers to be dispatched, until the io_context has been stopped, or
until the specified duration has elapsed.

@param rel_time The duration for which the call may block.

@return The number of handlers that were executed.
```

<a id="sym-1617975"></a>

## boost::asio::io_context::run_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 334 · prototype

```
std::size_t boost::asio::io_context::run_until(const chrono::time_point<Clock,Duration> & abs_time)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617456)

Комментарий исходника

```
The run_until() function blocks until all work has finished and there are
no more handlers to be dispatched, until the io_context has been stopped,
or until the specified time has been reached.

@param abs_time The time point until which the call may block.

@return The number of handlers that were executed.
```

<a id="sym-1617976"></a>

## boost::asio::io_context::run_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 353 · prototype

```
BOOST_ASIO_DECL count_type boost::asio::io_context::run_one()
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
deadlock. It is the caller's responsibility to avoid this.
```

<a id="sym-1617977"></a>

## boost::asio::io_context::run_one_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 367 · prototype

```
std::size_t boost::asio::io_context::run_one_for(const chrono::duration<Rep,Period> & rel_time)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617457)

Комментарий исходника

```
The run_one_for() function blocks until one handler has been dispatched,
until the io_context has been stopped, or until the specified duration has
elapsed.

@param rel_time The duration for which the call may block.

@return The number of handlers that were executed.
```

<a id="sym-1617978"></a>

## boost::asio::io_context::run_one_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 381 · prototype

```
std::size_t boost::asio::io_context::run_one_until(const chrono::time_point<Clock,Duration> & abs_time)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617458)

Комментарий исходника

```
The run_one_until() function blocks until one handler has been dispatched,
until the io_context has been stopped, or until the specified time has
been reached.

@param abs_time The time point until which the call may block.

@return The number of handlers that were executed.
```

<a id="sym-1617979"></a>

## boost::asio::io_context::poll

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 392 · prototype

```
BOOST_ASIO_DECL count_type boost::asio::io_context::poll()
```

Комментарий исходника

```
The poll() function runs handlers that are ready to run, without blocking,
until the io_context has been stopped or there are no more ready handlers.

@return The number of handlers that were executed.
```

<a id="sym-1617980"></a>

## boost::asio::io_context::poll_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 402 · prototype

```
BOOST_ASIO_DECL count_type boost::asio::io_context::poll_one()
```

Комментарий исходника

```
The poll_one() function runs at most one handler that is ready to run,
without blocking.

@return The number of handlers that were executed.
```

<a id="sym-1617981"></a>

## boost::asio::io_context::stop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 411 · prototype

```
BOOST_ASIO_DECL void boost::asio::io_context::stop()
```

Комментарий исходника

```
This function does not block, but instead simply signals the io_context to
stop. All invocations of its run() or run_one() member functions should
return as soon as possible. Subsequent calls to run(), run_one(), poll()
or poll_one() will return immediately until restart() is called.
```

<a id="sym-1617982"></a>

## boost::asio::io_context::stopped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 423 · prototype

```
BOOST_ASIO_DECL bool boost::asio::io_context::stopped() const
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

<a id="sym-1617983"></a>

## boost::asio::io_context::restart

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 436 · prototype

```
BOOST_ASIO_DECL void boost::asio::io_context::restart()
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

<a id="sym-1617984"></a>

## boost::asio::io_context::wrap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 468 · prototype

```
unspecified boost::asio::io_context::wrap(Handler handler)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617459)

<a id="sym-1617985"></a>

## boost::asio::io_context::io_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 472 · prototype

```
boost::asio::io_context::io_context(const io_context &)
```

Явное объявление · строки 472–472

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1617986"></a>

## boost::asio::io_context::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 473 · prototype

```
io_context & boost::asio::io_context::operator =(const io_context &)
```

Явное объявление · строки 473–473

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1617987"></a>

## boost::asio::io_context::add_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 476 · prototype

```
BOOST_ASIO_DECL impl_type & boost::asio::io_context::add_impl(impl_type * impl)
```

Комментарий исходника

```
Helper function to add the implementation.
```

<a id="sym-1617988"></a>

## boost::asio::io_context::basic_executor_type::basic_executor_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 501 · function

```
boost::asio::io_context::basic_executor_type::basic_executor_type(const basic_executor_type & other)
```

AST · строки 501–508

```
502 Инициализирует — : Allocator(static_cast<const Allocator&>(other)), target_(other.target_)
505 Если (Bits & outstanding_work_tracked)
506   Если (context_ptr())
507     Вызывает context_ptr()->impl_.work_started()
```

<a id="sym-1617989"></a>

## boost::asio::io_context::basic_executor_type::basic_executor_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 511 · function

```
boost::asio::io_context::basic_executor_type::basic_executor_type(basic_executor_type && other)
```

AST · строки 511–517

```
512 Инициализирует — : Allocator(static_cast<Allocator&&>(other)), target_(other.target_)
515 Если (Bits & outstanding_work_tracked)
516   Записывает в other.target_ значение 0
```

<a id="sym-1617990"></a>

## boost::asio::io_context::basic_executor_type::~basic_executor_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 520 · function

```
boost::asio::io_context::basic_executor_type::~basic_executor_type()
```

AST · строки 520–525

```
522 Если (Bits & outstanding_work_tracked)
523   Если (context_ptr())
524     Вызывает context_ptr()->impl_.work_finished()
```

<a id="sym-1617991"></a>

## boost::asio::io_context::basic_executor_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 528 · prototype

```
basic_executor_type & boost::asio::io_context::basic_executor_type::operator =(const basic_executor_type & other)
```

Комментарий исходника

```
Assignment operator.
```

<a id="sym-1617992"></a>

## boost::asio::io_context::basic_executor_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 531 · prototype

```
basic_executor_type & boost::asio::io_context::basic_executor_type::operator =(basic_executor_type && other)
```

Комментарий исходника

```
Move assignment operator.
```

<a id="sym-1617993"></a>

## boost::asio::io_context::basic_executor_type::require

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 549 · function

```
basic_executor_type boost::asio::io_context::basic_executor_type::require(execution::blocking_t::possibly_t) const
```

AST · строки 549–553

```
551 Возвращает basic_executor_type(context_ptr(), *this, bits() & ~blocking_never)
```

<a id="sym-1617994"></a>

## boost::asio::io_context::basic_executor_type::require

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 565 · function

```
basic_executor_type boost::asio::io_context::basic_executor_type::require(execution::blocking_t::never_t) const
```

AST · строки 565–569

```
567 Возвращает basic_executor_type(context_ptr(), *this, bits() | blocking_never)
```

<a id="sym-1617995"></a>

## boost::asio::io_context::basic_executor_type::require

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 581 · function

```
basic_executor_type boost::asio::io_context::basic_executor_type::require(execution::relationship_t::fork_t) const
```

AST · строки 581–585

```
583 Возвращает basic_executor_type(context_ptr(), *this, bits() & ~relationship_continuation)
```

<a id="sym-1617996"></a>

## boost::asio::io_context::basic_executor_type::require

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 597 · function

```
basic_executor_type boost::asio::io_context::basic_executor_type::require(execution::relationship_t::continuation_t) const
```

AST · строки 597–602

```
600 Возвращает basic_executor_type(context_ptr(), *this, bits() | relationship_continuation)
```

<a id="sym-1617997"></a>

## boost::asio::io_context::basic_executor_type::require

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 616 · function

```
basic_executor_type<Allocator,BOOST_ASIO_UNSPECIFIED (Bits|outstanding_work_tracked)> boost::asio::io_context::basic_executor_type::require(execution::outstanding_work_t::tracked_t) const
```

AST · строки 616–620

```
618 Возвращает basic_executor_type<Allocator, Bits | outstanding_work_tracked>( context_ptr(), *this, bits())
```

<a id="sym-1617998"></a>

## boost::asio::io_context::basic_executor_type::require

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 634 · function

```
basic_executor_type<Allocator,BOOST_ASIO_UNSPECIFIED (Bits & ~outstanding_work_tracked)> boost::asio::io_context::basic_executor_type::require(execution::outstanding_work_t::untracked_t) const
```

AST · строки 634–638

```
636 Возвращает basic_executor_type<Allocator, Bits & ~outstanding_work_tracked>( context_ptr(), *this, bits())
```

<a id="sym-1617999"></a>

## boost::asio::io_context::basic_executor_type::require

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 652 · function

```
basic_executor_type<OtherAllocator,Bits> boost::asio::io_context::basic_executor_type::require(execution::allocator_t<OtherAllocator> a) const
```

AST · строки 652–656

```
654 Возвращает basic_executor_type<OtherAllocator, Bits>( context_ptr(), a.value(), bits())
```

<a id="sym-1618000"></a>

## boost::asio::io_context::basic_executor_type::require

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/io_context.hpp, строка 669 · function

```
basic_executor_type<std::allocator<void>,Bits> boost::asio::io_context::basic_executor_type::require(execution::allocator_t<void>) const
```

AST · строки 669–673

```
671 Возвращает basic_executor_type<std::allocator<void>, Bits>( context_ptr(), std::allocator<void>(), bits())
```

