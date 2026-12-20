# Записи 555001–556000

[По модулям](README.md) · [Предыдущий том](symbols-0555.md) · [Следующий том](symbols-0557.md)

<a id="sym-555001"></a>

## FOnlineIdentityGoogle::DiscoveryRequest_HttpRequestComplete

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.cpp, строка 38 · function

```
void FOnlineIdentityGoogle::DiscoveryRequest_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded,PendingLoginRequestCb LoginCb)
```

AST · строки 38–45

```
40 Вызывает FOnlineIdentityGoogleCommon::DiscoveryRequest_HttpRequestComplete(HttpRequest, HttpResponse, bSucceeded, LoginCb)
41 Если (Endpoints.IsValid())
43   Записывает в LoginURLDetails.LoginUrl значение Endpoints.AuthEndpoint
```

<a id="sym-555002"></a>

## FOnlineIdentityGoogle::Login

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.cpp, строка 47 · function

```
bool FOnlineIdentityGoogle::Login(int32 LocalUserNum,const FOnlineAccountCredentials & AccountCredentials)
```

Внешние ветви препроцессора по исходному тексту

```
#if USES_RESTFUL_GOOGLE
```

AST · строки 47–123

```
49 Объявляет — FString ErrorStr;
51 Если (bHasLoginOutstanding)
53   Записывает в ErrorStr значение FString::Printf(TEXT("Registration already pending for user"))
55 Иначе
55   Если (!LoginURLDetails.IsValid())
57     Записывает в ErrorStr значение FString::Printf(TEXT("OnlineSubsystemGoogle is improperly configured in DefaultEngine.ini LoginRedirectUrl=%s RedirectPort=%d ClientId=%s"), *LoginURLDetails.LoginRedirectUrl, LoginURLDetails.RedirectPort, *LoginURLDetails.ClientId)
60   Иначе
62     Если (LocalUserNum < 0 || LocalUserNum >= MAX_LOCAL_PLAYERS)
64       Записывает в ErrorStr значение FString::Printf(TEXT("Invalid LocalUserNum=%d"), LocalUserNum)
66     Иначе
68       Объявляет — PendingLoginRequestCb PendingLoginFn;
69       Если (!AccountCredentials.Id.IsEmpty() && !AccountCredentials.Token.IsEmpty() && AccountCredentials.Type == GetAuthType())
71         Объявляет — const FString AccessToken = AccountCredentials.Token;
72         Записывает в PendingLoginFn значение [this, LocalUserNum, AccessToken](bool bWasSuccessful) { if (bWasSuccessful) { LoginURLDetails.LoginUrl = Endpoints.AuthEndpoint; FAuthTokenGoogle AuthToken(AccessToken, EGoogleRefreshToken::GoogleRefreshToken); Login(LocalUserNum, AuthToken, FOnLoginCompleteDelegate::CreateRaw(this, &FOnlineIdentityGoogle::OnAccessTokenLoginComplete)); } else { const FString ErrorStr = TEXT("Error retrieving discovery service"); OnLoginAttemptComplete(LocalUserNum, ErrorStr); } }
88       Иначе
90         Записывает в PendingLoginFn значение [this, LocalUserNum](bool bWasSuccessful) { if (bWasSuccessful) { LoginURLDetails.LoginUrl = Endpoints.AuthEndpoint; IOnlineExternalUIPtr OnlineExternalUI = GoogleSubsystem->GetExternalUIInterface(); if (ensure(OnlineExternalUI.IsValid())) { LoginURLDetails.GenerateNonce(); FOnLoginUIClosedDelegate CompletionDelegate = FOnLoginUIClosedDelegate::CreateRaw(this, &FOnlineIdentityGoogle::OnExternalUILoginComplete); OnlineExternalUI->ShowLoginUI(LocalUserNum, true, false, CompletionDelegate); } } else { const FString ErrorStr = TEXT("Error retrieving discovery service"); OnLoginAttemptComplete(LocalUserNum, ErrorStr); } }
111       Записывает в bHasLoginOutstanding значение true
112       Вызывает RetrieveDiscoveryDocument(MoveTemp(PendingLoginFn))
116 Если (!ErrorStr.IsEmpty())
118   Вызывает UE_LOG_ONLINE_IDENTITY(Error, TEXT("FOnlineIdentityGoogle::Login() failed: %s"), *ErrorStr)
119   Вызывает OnLoginAttemptComplete(LocalUserNum, ErrorStr)
120   Возвращает false
122 Возвращает true
```

<a id="sym-555003"></a>

## FOnlineIdentityGoogle::Login::__anonab744a3c0102

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.cpp, строка 73 · function

```
FOnlineIdentityGoogle::Login::__anonab744a3c0102(bool bWasSuccessful)
```

Лямбда AST · строки 73–86

```
72 Захват лямбды — [this, LocalUserNum, AccessToken]
74 Если (bWasSuccessful)
76   Записывает в LoginURLDetails.LoginUrl значение Endpoints.AuthEndpoint
78   Объявляет — FAuthTokenGoogle AuthToken(AccessToken, EGoogleRefreshToken::GoogleRefreshToken);
79   Вызывает Login(LocalUserNum, AuthToken, FOnLoginCompleteDelegate::CreateRaw(this, &FOnlineIdentityGoogle::OnAccessTokenLoginComplete))
81 Иначе
83   Объявляет — const FString ErrorStr = TEXT("Error retrieving discovery service");
84   Вызывает OnLoginAttemptComplete(LocalUserNum, ErrorStr)
```

<a id="sym-555004"></a>

## FOnlineIdentityGoogle::Login::__anonab744a3c0202

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.cpp, строка 91 · function

```
FOnlineIdentityGoogle::Login::__anonab744a3c0202(bool bWasSuccessful)
```

Лямбда AST · строки 91–108

```
90 Захват лямбды — [this, LocalUserNum]
92 Если (bWasSuccessful)
94   Записывает в LoginURLDetails.LoginUrl значение Endpoints.AuthEndpoint
95   Объявляет — IOnlineExternalUIPtr OnlineExternalUI = GoogleSubsystem->GetExternalUIInterface();
96   Если (ensure(OnlineExternalUI.IsValid()))
98     Вызывает LoginURLDetails.GenerateNonce()
99     Объявляет — FOnLoginUIClosedDelegate CompletionDelegate = FOnLoginUIClosedDelegate::CreateRaw(this, &FOnlineIdentityGoogle::OnExternalUILoginComplete);
100     Вызывает OnlineExternalUI->ShowLoginUI(LocalUserNum, true, false, CompletionDelegate)
103 Иначе
105   Объявляет — const FString ErrorStr = TEXT("Error retrieving discovery service");
106   Вызывает OnLoginAttemptComplete(LocalUserNum, ErrorStr)
```

<a id="sym-555005"></a>

## FOnlineIdentityGoogle::Login

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.cpp, строка 125 · function

```
void FOnlineIdentityGoogle::Login(int32 LocalUserNum,const FAuthTokenGoogle & InToken,const FOnLoginCompleteDelegate & InCompletionDelegate)
```

Внешние ветви препроцессора по исходному тексту

```
#if USES_RESTFUL_GOOGLE
```

AST · строки 125–170

```
127 Объявляет — TFunction<void(int32, bool, const FAuthTokenGoogle&, const FString&)> NextFn = [this, InCompletionDelegate](int32 InLocalUserNum, bool bWasSuccessful, const FAuthTokenGoogle& InAuthToken, const FString& ErrorStr) { FOnProfileRequestComplete ProfileCompletionDelegate = FOnProfileRequestComplete::CreateLambda([this, InCompletionDelegate](int32 ProfileLocalUserNum, bool bWasSuccessful, const FString& ErrorStr) { if (bWasSuccessful) { InCompletionDelegate.ExecuteIfBound(ProfileLocalUserNum, bWasSuccessful, *GetUniquePlayerId(ProfileLocalUserNum), ErrorStr); } else { InCompletionDelegate.ExecuteIfBound(ProfileLocalUserNum, bWasSuccessful, *FUniqueNetIdGoogle::EmptyId(), ErrorStr); } }); if (bWasSuccessful) { ProfileRequest(InLocalUserNum, InAuthToken, ProfileCompletionDelegate); } else { InCompletionDelegate.ExecuteIfBound(InLocalUserNum, bWasSuccessful, *FUniqueNetIdGoogle::EmptyId(), ErrorStr); } };
152 Если (InToken.AuthType == EGoogleAuthTokenType::ExchangeToken)
154   Объявляет — FOnExchangeRequestComplete CompletionDelegate = FOnExchangeRequestComplete::CreateLambda([NextFn](int32 InLocalUserNum, bool bWasSuccessful, const FAuthTokenGoogle& InAuthToken, const FString& ErrorStr) { NextFn(InLocalUserNum, bWasSuccessful, InAuthToken, ErrorStr); });
159   Вызывает ExchangeCode(LocalUserNum, InToken, CompletionDelegate)
161 Иначе
161   Если (InToken.AuthType == EGoogleAuthTokenType::RefreshToken)
163     Объявляет — FOnRefreshAuthRequestComplete CompletionDelegate = FOnRefreshAuthRequestComplete::CreateLambda([NextFn](int32 InLocalUserNum, bool bWasSuccessful, const FAuthTokenGoogle& InAuthToken, const FString& ErrorStr) { NextFn(InLocalUserNum, bWasSuccessful, InAuthToken, ErrorStr); });
168     Вызывает RefreshAuth(LocalUserNum, InToken, CompletionDelegate)
```

<a id="sym-555006"></a>

## FOnlineIdentityGoogle::Login::__anonab744a3c0302

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.cpp, строка 129 · function

```
FOnlineIdentityGoogle::Login::__anonab744a3c0302(int32 InLocalUserNum, bool bWasSuccessful, const FAuthTokenGoogle& InAuthToken, const FString& ErrorStr)
```

Лямбда AST · строки 129–150

```
128 Захват лямбды — [this, InCompletionDelegate]
130 Объявляет — FOnProfileRequestComplete ProfileCompletionDelegate = FOnProfileRequestComplete::CreateLambda([this, InCompletionDelegate](int32 ProfileLocalUserNum, bool bWasSuccessful, const FString& ErrorStr) { if (bWasSuccessful) { InCompletionDelegate.ExecuteIfBound(ProfileLocalUserNum, bWasSuccessful, *GetUniquePlayerId(ProfileLocalUserNum), ErrorStr); } else { InCompletionDelegate.ExecuteIfBound(ProfileLocalUserNum, bWasSuccessful, *FUniqueNetIdGoogle::EmptyId(), ErrorStr); } });
142 Если (bWasSuccessful)
144   Вызывает ProfileRequest(InLocalUserNum, InAuthToken, ProfileCompletionDelegate)
146 Иначе
148   Вызывает InCompletionDelegate.ExecuteIfBound(InLocalUserNum, bWasSuccessful, *FUniqueNetIdGoogle::EmptyId(), ErrorStr)
```

<a id="sym-555007"></a>

## FOnlineIdentityGoogle::Login::__anonab744a3c0302::__anonab744a3c0402

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.cpp, строка 131 · function

```
FOnlineIdentityGoogle::Login::__anonab744a3c0302::__anonab744a3c0402(int32 ProfileLocalUserNum, bool bWasSuccessful, const FString& ErrorStr)
```

Лямбда AST · строки 131–140

```
130 Захват лямбды — [this, InCompletionDelegate]
132 Если (bWasSuccessful)
134   Вызывает InCompletionDelegate.ExecuteIfBound(ProfileLocalUserNum, bWasSuccessful, *GetUniquePlayerId(ProfileLocalUserNum), ErrorStr)
136 Иначе
138   Вызывает InCompletionDelegate.ExecuteIfBound(ProfileLocalUserNum, bWasSuccessful, *FUniqueNetIdGoogle::EmptyId(), ErrorStr)
```

<a id="sym-555008"></a>

## FOnlineIdentityGoogle::Login::__anonab744a3c0502

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.cpp, строка 155 · function

```
FOnlineIdentityGoogle::Login::__anonab744a3c0502(int32 InLocalUserNum, bool bWasSuccessful, const FAuthTokenGoogle& InAuthToken, const FString& ErrorStr)
```

Лямбда AST · строки 155–157

```
154 Захват лямбды — [NextFn]
156 Вызывает NextFn(InLocalUserNum, bWasSuccessful, InAuthToken, ErrorStr)
```

<a id="sym-555009"></a>

## FOnlineIdentityGoogle::Login::__anonab744a3c0602

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.cpp, строка 164 · function

```
FOnlineIdentityGoogle::Login::__anonab744a3c0602(int32 InLocalUserNum, bool bWasSuccessful, const FAuthTokenGoogle& InAuthToken, const FString& ErrorStr)
```

Лямбда AST · строки 164–166

```
163 Захват лямбды — [NextFn]
165 Вызывает NextFn(InLocalUserNum, bWasSuccessful, InAuthToken, ErrorStr)
```

<a id="sym-555010"></a>

## FOnlineIdentityGoogle::OnAccessTokenLoginComplete

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.cpp, строка 172 · function

```
void FOnlineIdentityGoogle::OnAccessTokenLoginComplete(int32 LocalUserNum,bool bWasSuccessful,const FUniqueNetId & UniqueId,const FString & Error)
```

Внешние ветви препроцессора по исходному тексту

```
#if USES_RESTFUL_GOOGLE
```

Передаёт управление OnLoginAttemptComplete с аргументами LocalUserNum, Error. Сам вызов записан как отдельная инструкция.

AST · строки 172–175

```
174 Вызывает OnLoginAttemptComplete(LocalUserNum, Error)
```

<a id="sym-555011"></a>

## FOnlineIdentityGoogle::OnExternalUILoginComplete

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.cpp, строка 177 · function

```
void FOnlineIdentityGoogle::OnExternalUILoginComplete(FUniqueNetIdPtr UniqueId,const int ControllerIndex,const FOnlineError & Error)
```

AST · строки 177–182

```
179 Объявляет — const FString& ErrorStr = Error.GetErrorCode();
180 Объявляет — const bool bWasSuccessful = Error.WasSuccessful() && UniqueId.IsValid() && UniqueId->IsValid();
181 Вызывает OnAccessTokenLoginComplete(ControllerIndex, bWasSuccessful, bWasSuccessful ? *UniqueId : *FUniqueNetIdGoogle::EmptyId(), ErrorStr)
```

<a id="sym-555012"></a>

## FOnlineIdentityGoogle::OnLoginAttemptComplete

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.cpp, строка 184 · function

```
void FOnlineIdentityGoogle::OnLoginAttemptComplete(int32 LocalUserNum,const FString & ErrorStr)
```

Внешние ветви препроцессора по исходному тексту

```
#if USES_RESTFUL_GOOGLE
```

AST · строки 184–208

```
186 Объявляет — const FString ErrorStrCopy(ErrorStr);
188 Записывает в bHasLoginOutstanding значение false
189 Если (GetLoginStatus(LocalUserNum) == ELoginStatus::LoggedIn)
191   Вызывает UE_LOG_ONLINE_IDENTITY(Display, TEXT("Google login was successful"))
192   Объявляет — FUniqueNetIdPtr UserId = GetUniquePlayerId(LocalUserNum);
193   Вызывает check(UserId.IsValid())
195   Вызывает GoogleSubsystem->ExecuteNextTick([this, UserId, LocalUserNum, ErrorStrCopy]() { TriggerOnLoginCompleteDelegates(LocalUserNum, true, *UserId, ErrorStrCopy); TriggerOnLoginStatusChangedDelegates(LocalUserNum, ELoginStatus::NotLoggedIn, ELoginStatus::LoggedIn, *UserId); })
201 Иначе
203   Вызывает GoogleSubsystem->ExecuteNextTick([this, LocalUserNum, ErrorStrCopy]() { TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdGoogle::EmptyId(), ErrorStrCopy); })
```

<a id="sym-555013"></a>

## FOnlineIdentityGoogle::OnLoginAttemptComplete::__anonab744a3c0702

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.cpp, строка 196 · function

```
FOnlineIdentityGoogle::OnLoginAttemptComplete::__anonab744a3c0702()
```

Лямбда AST · строки 196–199

```
195 Захват лямбды — [this, UserId, LocalUserNum, ErrorStrCopy]
197 Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, true, *UserId, ErrorStrCopy)
198 Вызывает TriggerOnLoginStatusChangedDelegates(LocalUserNum, ELoginStatus::NotLoggedIn, ELoginStatus::LoggedIn, *UserId)
```

<a id="sym-555014"></a>

## FOnlineIdentityGoogle::OnLoginAttemptComplete::__anonab744a3c0802

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.cpp, строка 204 · function

```
FOnlineIdentityGoogle::OnLoginAttemptComplete::__anonab744a3c0802()
```

Лямбда AST · строки 204–206

```
203 Захват лямбды — [this, LocalUserNum, ErrorStrCopy]
205 Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdGoogle::EmptyId(), ErrorStrCopy)
```

<a id="sym-555015"></a>

## FOnlineIdentityGoogle::ExchangeCode

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.cpp, строка 210 · function

```
void FOnlineIdentityGoogle::ExchangeCode(int32 LocalUserNum,const FAuthTokenGoogle & InExchangeToken,FOnExchangeRequestComplete & InCompletionDelegate)
```

AST · строки 210–261

```
212 Объявляет — FString ErrorStr;
213 Объявляет — bool bStarted = false;
214 Если (LocalUserNum >= 0 && LocalUserNum < MAX_LOCAL_PLAYERS)
216   Если (Endpoints.IsValid() && !Endpoints.TokenEndpoint.IsEmpty())
218     Если (InExchangeToken.IsValid())
220       Вызывает check(InExchangeToken.AuthType == EGoogleAuthTokenType::ExchangeToken)
221       Записывает в bStarted значение true
223       Объявляет — const FString RedirectURL = LoginURLDetails.GetRedirectURL();
224       Объявляет — const FString PostContent = FString::Printf(TEXT("code=%s&client_id=%s&client_secret=%s&redirect_uri=%s&grant_type=authorization_code"), *InExchangeToken.AccessToken, *GoogleSubsystem->GetAppId(), *ClientSecret, *RedirectURL);
231       Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
233       Вызывает HttpRequest->OnProcessRequestComplete().BindRaw(this, &FOnlineIdentityGoogle::ExchangeRequest_HttpRequestComplete, LocalUserNum, InExchangeToken, InCompletionDelegate)
234       Вызывает HttpRequest->SetURL(Endpoints.TokenEndpoint)
235       Вызывает HttpRequest->SetHeader(TEXT("Content-Type"), TEXT("application/x-www-form-urlencoded"))
236       Вызывает HttpRequest->SetVerb(TEXT("POST"))
238       Вызывает HttpRequest->SetContentAsString(PostContent)
239       Вызывает HttpRequest->ProcessRequest()
241     Иначе
243       Записывает в ErrorStr значение TEXT("No access token specified")
246   Иначе
248     Записывает в ErrorStr значение TEXT("Invalid Google endpoint")
251 Иначе
253   Записывает в ErrorStr значение TEXT("Invalid local user num")
256 Если (!bStarted)
258   Объявляет — FAuthTokenGoogle EmptyAuthToken;
259   Вызывает InCompletionDelegate.ExecuteIfBound(LocalUserNum, false, EmptyAuthToken, ErrorStr)
```

<a id="sym-555016"></a>

## FOnlineIdentityGoogle::ExchangeRequest_HttpRequestComplete

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.cpp, строка 263 · function

```
void FOnlineIdentityGoogle::ExchangeRequest_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded,int32 InLocalUserNum,FAuthTokenGoogle InExchangeToken,FOnExchangeRequestComplete InCompletionDelegate)
```

AST · строки 263–312

```
265 Объявляет — bool bResult = false;
266 Объявляет — FString ResponseStr, ErrorStr;
268 Объявляет — FAuthTokenGoogle AuthToken;
270 Если (bSucceeded && HttpResponse.IsValid())
273   Записывает в ResponseStr значение HttpResponse->GetContentAsString()
274   Если (EHttpResponseCodes::IsOk(HttpResponse->GetResponseCode()))
276     Вызывает UE_LOG_ONLINE_IDENTITY(Verbose, TEXT("ExchangeCode request complete. url=%s code=%d response=%s"), *HttpRequest->GetURL(), HttpResponse->GetResponseCode(), *ResponseStr)
279     Если (AuthToken.Parse(ResponseStr))
281       Записывает в bResult значение true
283     Иначе
285       Записывает в ErrorStr значение FString::Printf(TEXT("Failed to parse auth json"))
288   Иначе
290     Объявляет — FErrorGoogle Error;
291     Если (Error.FromJson(ResponseStr) && !Error.Error_Description.IsEmpty())
293       Записывает в ErrorStr значение Error.Error_Description
295     Иначе
297       Записывает в ErrorStr значение FString::Printf(TEXT("Failed to parse Google error %s"), *ResponseStr)
301 Иначе
303   Записывает в ErrorStr значение TEXT("No response")
306 Если (!ErrorStr.IsEmpty())
308   Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("Exchange request failed. %s"), *ErrorStr)
311 Вызывает InCompletionDelegate.ExecuteIfBound(InLocalUserNum, bResult, AuthToken, ErrorStr)
```

<a id="sym-555017"></a>

## FOnlineIdentityGoogle::RefreshAuth

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.cpp, строка 314 · function

```
void FOnlineIdentityGoogle::RefreshAuth(int32 LocalUserNum,const FAuthTokenGoogle & InAuthToken,FOnRefreshAuthRequestComplete & InCompletionDelegate)
```

AST · строки 314–363

```
316 Объявляет — FString ErrorStr;
317 Объявляет — bool bStarted = false;
318 Если (LocalUserNum >= 0 && LocalUserNum < MAX_LOCAL_PLAYERS)
320   Если (Endpoints.IsValid() && !Endpoints.TokenEndpoint.IsEmpty())
322     Если (InAuthToken.IsValid())
324       Вызывает check(InAuthToken.AuthType == EGoogleAuthTokenType::AccessToken || InAuthToken.AuthType == EGoogleAuthTokenType::RefreshToken)
325       Записывает в bStarted значение true
327       Объявляет — const FString PostContent = FString::Printf(TEXT("client_id=%s&client_secret=%s&refresh_token=%s&grant_type=refresh_token"), *GoogleSubsystem->GetAppId(), *ClientSecret, *InAuthToken.RefreshToken);
333       Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
335       Вызывает HttpRequest->OnProcessRequestComplete().BindRaw(this, &FOnlineIdentityGoogle::RefreshAuthRequest_HttpRequestComplete, LocalUserNum, InAuthToken, InCompletionDelegate)
336       Вызывает HttpRequest->SetURL(Endpoints.TokenEndpoint)
337       Вызывает HttpRequest->SetHeader(TEXT("Content-Type"), TEXT("application/x-www-form-urlencoded"))
338       Вызывает HttpRequest->SetVerb(TEXT("POST"))
340       Вызывает HttpRequest->SetContentAsString(PostContent)
341       Вызывает HttpRequest->ProcessRequest()
343     Иначе
345       Записывает в ErrorStr значение TEXT("No access token specified")
348   Иначе
350     Записывает в ErrorStr значение TEXT("Invalid Google endpoint")
353 Иначе
355   Записывает в ErrorStr значение TEXT("Invalid local user num")
358 Если (!bStarted)
360   Объявляет — FAuthTokenGoogle EmptyAuthToken;
361   Вызывает InCompletionDelegate.ExecuteIfBound(LocalUserNum, false, EmptyAuthToken, ErrorStr)
```

<a id="sym-555018"></a>

## FOnlineIdentityGoogle::RefreshAuthRequest_HttpRequestComplete

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.cpp, строка 365 · function

```
void FOnlineIdentityGoogle::RefreshAuthRequest_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded,int32 InLocalUserNum,FAuthTokenGoogle InOldAuthToken,FOnRefreshAuthRequestComplete InCompletionDelegate)
```

AST · строки 365–414

```
367 Объявляет — bool bResult = false;
368 Объявляет — FString ResponseStr, ErrorStr;
370 Объявляет — FAuthTokenGoogle AuthToken;
372 Если (bSucceeded && HttpResponse.IsValid())
375   Записывает в ResponseStr значение HttpResponse->GetContentAsString()
376   Если (EHttpResponseCodes::IsOk(HttpResponse->GetResponseCode()))
378     Вызывает UE_LOG_ONLINE_IDENTITY(Verbose, TEXT("RefreshAuth request complete. url=%s code=%d response=%s"), *HttpRequest->GetURL(), HttpResponse->GetResponseCode(), *ResponseStr)
381     Если (AuthToken.Parse(ResponseStr, InOldAuthToken))
383       Записывает в bResult значение true
385     Иначе
387       Записывает в ErrorStr значение FString::Printf(TEXT("Failed to parse refresh auth json"))
390   Иначе
392     Объявляет — FErrorGoogle Error;
393     Если (Error.FromJson(ResponseStr) && !Error.Error_Description.IsEmpty())
395       Записывает в ErrorStr значение Error.Error_Description
397     Иначе
399       Записывает в ErrorStr значение FString::Printf(TEXT("Failed to parse Google error %s"), *ResponseStr)
403 Иначе
405   Записывает в ErrorStr значение TEXT("No response")
408 Если (!ErrorStr.IsEmpty())
410   Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("RefreshAuth request failed. %s"), *ErrorStr)
413 Вызывает InCompletionDelegate.ExecuteIfBound(InLocalUserNum, bResult, AuthToken, ErrorStr)
```

<a id="sym-555019"></a>

## FOnlineIdentityGoogle::Logout

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.cpp, строка 416 · function

```
bool FOnlineIdentityGoogle::Logout(int32 LocalUserNum)
```

Внешние ветви препроцессора по исходному тексту

```
#if USES_RESTFUL_GOOGLE
```

AST · строки 416–452

```
418 Объявляет — bool bResult = false;
419 Объявляет — FUniqueNetIdPtr UserId = GetUniquePlayerId(LocalUserNum);
420 Если (UserId.IsValid())
423   Вызывает UserAccounts.Remove(UserId->ToString())
425   Вызывает UserIds.Remove(LocalUserNum)
427   Вызывает GConfig->GetArray(TEXT("OnlineSubsystemGoogle.OnlineIdentityGoogle"), TEXT("ScopeFields"), LoginURLDetails.ScopeFields, GEngineIni)
429   Вызывает LoginURLDetails.ScopeFields.AddUnique(TEXT(GOOGLE_PERM_PUBLIC_PROFILE))
431   Вызывает TriggerOnLoginFlowLogoutDelegates(LoginDomains)
434   Вызывает GoogleSubsystem->ExecuteNextTick([this, LocalUserNum, UserId]() { TriggerOnLogoutCompleteDelegates(LocalUserNum, true); TriggerOnLoginStatusChangedDelegates(LocalUserNum, ELoginStatus::LoggedIn, ELoginStatus::NotLoggedIn, *UserId); })
440   Записывает в bResult значение true
442 Иначе
444   Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("No logged in user found for LocalUserNum=%d."), LocalUserNum)
445   Вызывает GoogleSubsystem->ExecuteNextTick([this, LocalUserNum]() { TriggerOnLogoutCompleteDelegates(LocalUserNum, false); })
451 Возвращает bResult
```

<a id="sym-555020"></a>

## FOnlineIdentityGoogle::Logout::__anonab744a3c0902

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.cpp, строка 435 · function

```
FOnlineIdentityGoogle::Logout::__anonab744a3c0902()
```

Лямбда AST · строки 435–438

```
434 Захват лямбды — [this, LocalUserNum, UserId]
436 Вызывает TriggerOnLogoutCompleteDelegates(LocalUserNum, true)
437 Вызывает TriggerOnLoginStatusChangedDelegates(LocalUserNum, ELoginStatus::LoggedIn, ELoginStatus::NotLoggedIn, *UserId)
```

<a id="sym-555021"></a>

## FOnlineIdentityGoogle::Logout::__anonab744a3c0a02

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.cpp, строка 446 · function

```
FOnlineIdentityGoogle::Logout::__anonab744a3c0a02()
```

Лямбда AST · строки 446–448

```
445 Захват лямбды — [this, LocalUserNum]
447 Вызывает TriggerOnLogoutCompleteDelegates(LocalUserNum, false)
```

<a id="sym-555022"></a>

## DECLARE_DELEGATE_FourParams

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.h, строка 23 · prototype

```
DECLARE_DELEGATE_FourParams(FOnExchangeRequestComplete,int32,bool,const FAuthTokenGoogle &,const FString &)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnExchangeRequestComplete,int32,bool,const FAuthTokenGoogle &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-555023"></a>

## DECLARE_DELEGATE_FourParams

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.h, строка 33 · prototype

```
DECLARE_DELEGATE_FourParams(FOnRefreshAuthRequestComplete,int32,bool,const FAuthTokenGoogle &,const FString &)
```

Явное объявление · строки 33–33

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRefreshAuthRequestComplete,int32,bool,const FAuthTokenGoogle &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-555024"></a>

## FUserOnlineAccountGoogle::FUserOnlineAccountGoogle

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.h, строка 40 · function

```
FUserOnlineAccountGoogle::FUserOnlineAccountGoogle(const FString & InUserId=FString (),const FAuthTokenGoogle & InAuthToken=FAuthTokenGoogle ())
```

AST · строки 40–43

```
41 Инициализирует — : FUserOnlineAccountGoogleCommon(InUserId, InAuthToken)
42 Пустое тело функции.
```

<a id="sym-555025"></a>

## FUserOnlineAccountGoogle::~FUserOnlineAccountGoogle

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.h, строка 45 · function

```
FUserOnlineAccountGoogle::~FUserOnlineAccountGoogle()
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-555026"></a>

## FGoogleLoginURL::IsValid

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.h, строка 70 · function

```
bool FGoogleLoginURL::IsValid() const
```

AST · строки 70–74

```
73 Возвращает !LoginRedirectUrl.IsEmpty() && !ClientId.IsEmpty() && (RedirectPort > 0) && (ScopeFields.Num() > 0)
```

<a id="sym-555027"></a>

## FGoogleLoginURL::GenerateNonce

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.h, строка 76 · function

```
FString FGoogleLoginURL::GenerateNonce()
```

AST · строки 76–81

```
79 Записывает в State значение FString::FromInt(FMath::Rand() % 100000)
80 Возвращает State
```

<a id="sym-555028"></a>

## FGoogleLoginURL::GetRedirectURL

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.h, строка 83 · function

```
FString FGoogleLoginURL::GetRedirectURL() const
```

AST · строки 83–87

```
86 Возвращает FString::Printf(TEXT("%s:%d"), *LoginRedirectUrl, RedirectPort)
```

<a id="sym-555029"></a>

## FGoogleLoginURL::GetURL

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.h, строка 89 · function

```
FString FGoogleLoginURL::GetURL() const
```

AST · строки 89–103

```
91 Объявляет — FString Scopes = FString::Join(ScopeFields, TEXT(" "));
93 Объявляет — const FString Redirect = GetRedirectURL();
95 Объявляет — const FString ParamsString = FString::Printf(TEXT("redirect_uri=%s&scope=%s&response_type=code&client_id=%s&state=%s"), *Redirect, *FPlatformHttp::UrlEncode(Scopes), *ClientId, *State);
99 Объявляет — const FString URLString = FString::Printf(TEXT("%s?%s%s"), *LoginUrl, *ParamsString, bRequestOfflineAccess?TEXT("&access_type=offline"):TEXT(""));
102 Возвращает URLString
```

<a id="sym-555030"></a>

## FOnlineIdentityGoogle::Login

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.h, строка 125 · prototype

```
bool FOnlineIdentityGoogle::Login(int32 LocalUserNum,const FOnlineAccountCredentials & AccountCredentials)
```

[Разбор связанной реализации](symbols-0556.md#sym-555002)

<a id="sym-555031"></a>

## FOnlineIdentityGoogle::Logout

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.h, строка 126 · prototype

```
bool FOnlineIdentityGoogle::Logout(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0556.md#sym-555019)

<a id="sym-555032"></a>

## FOnlineIdentityGoogle::FOnlineIdentityGoogle

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.h, строка 130 · prototype

```
FOnlineIdentityGoogle::FOnlineIdentityGoogle(FOnlineSubsystemGoogle * InSubsystem)
```

[Разбор связанной реализации](symbols-0555.md#sym-555000)

<a id="sym-555033"></a>

## FOnlineIdentityGoogle::~FOnlineIdentityGoogle

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.h, строка 135 · function

```
FOnlineIdentityGoogle::~FOnlineIdentityGoogle()
```

Внешние ветви препроцессора по исходному тексту

```
#if USES_RESTFUL_GOOGLE
```

AST · строки 135–137

```
136 Пустое тело функции.
```

<a id="sym-555034"></a>

## FOnlineIdentityGoogle::Login

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.h, строка 152 · prototype

```
void FOnlineIdentityGoogle::Login(int32 LocalUserNum,const FAuthTokenGoogle & InToken,const FOnLoginCompleteDelegate & InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0556.md#sym-555005)

Комментарий исходника

```
Login with an existing token
If an exchange token has been given, it will convert to access/refresh before continuing login
If an older access token has been given, it will refresh the token before continuing login

@param LocalUserNum id of the local user initiating the request
@param InToken exchange or refresh token already received from Google
@param InCompletionDelegate delegate to fire when operation completes
```

<a id="sym-555035"></a>

## FOnlineIdentityGoogle::GetLoginURLDetails

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.h, строка 155 · function

```
const FGoogleLoginURL & FOnlineIdentityGoogle::GetLoginURLDetails() const
```

Границы Ctags · строки 155–155

```
155 Возвращает LoginURLDetails
```

<a id="sym-555036"></a>

## FOnlineIdentityGoogle::ExchangeCode

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.h, строка 164 · prototype

```
void FOnlineIdentityGoogle::ExchangeCode(int32 LocalUserNum,const FAuthTokenGoogle & InExchangeToken,FOnExchangeRequestComplete & InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0556.md#sym-555015)

Комментарий исходника

```
Exchange the Google auth token for actual user access/refresh tokens

@param LocalUserNum id of the local user initiating the request
@param InExchangeToken token received from user consent login flow
@param InCompletionDelegate delegate to fire when operation completes
```

<a id="sym-555037"></a>

## FOnlineIdentityGoogle::RefreshAuth

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.h, строка 173 · prototype

```
void FOnlineIdentityGoogle::RefreshAuth(int32 LocalUserNum,const FAuthTokenGoogle & InAuthToken,FOnRefreshAuthRequestComplete & InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0556.md#sym-555017)

Комментарий исходника

```
Refresh an existing Google auth token

@param LocalUserNum id of the local user initiating the request
@param InAuthToken existing valid auth token with refresh token included
@param InCompletionDelegate delegate to fire when operation completes
```

<a id="sym-555038"></a>

## FOnlineIdentityGoogle::DiscoveryRequest_HttpRequestComplete

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.h, строка 178 · prototype

```
void FOnlineIdentityGoogle::DiscoveryRequest_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded,PendingLoginRequestCb LoginCb)
```

[Разбор связанной реализации](symbols-0556.md#sym-555001)

Комментарий исходника

```
FOnlineIdentityGoogleCommon
```

<a id="sym-555039"></a>

## FOnlineIdentityGoogle::OnLoginAttemptComplete

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.h, строка 181 · prototype

```
void FOnlineIdentityGoogle::OnLoginAttemptComplete(int32 LocalUserNum,const FString & ErrorStr)
```

[Разбор связанной реализации](symbols-0556.md#sym-555012)

<a id="sym-555040"></a>

## FOnlineIdentityGoogle::ExchangeRequest_HttpRequestComplete

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.h, строка 186 · prototype

```
void FOnlineIdentityGoogle::ExchangeRequest_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded,int32 InLocalUserNum,FAuthTokenGoogle InExchangeToken,FOnExchangeRequestComplete InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0556.md#sym-555016)

Комментарий исходника

```
Delegate called when a token exchange has completed
```

<a id="sym-555041"></a>

## FOnlineIdentityGoogle::RefreshAuthRequest_HttpRequestComplete

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.h, строка 191 · prototype

```
void FOnlineIdentityGoogle::RefreshAuthRequest_HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded,int32 InLocalUserNum,FAuthTokenGoogle InOldAuthToken,FOnRefreshAuthRequestComplete InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0556.md#sym-555018)

Комментарий исходника

```
Delegate called when a refresh auth request has completed
```

<a id="sym-555042"></a>

## FOnlineIdentityGoogle::OnAccessTokenLoginComplete

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.h, строка 201 · prototype

```
void FOnlineIdentityGoogle::OnAccessTokenLoginComplete(int32 LocalUserNum,bool bWasSuccessful,const FUniqueNetId & UserId,const FString & Error)
```

[Разбор связанной реализации](symbols-0556.md#sym-555010)

Комментарий исходника

```
Delegate fired when the internal call to Login() with AccessToken is specified

@param LocalUserNum index of the local user initiating the request
@param bWasSuccessful was the login call successful
@param UserId user id of the logged in user, or null if login failed
@param Error error string if applicable
```

<a id="sym-555043"></a>

## FOnlineIdentityGoogle::OnExternalUILoginComplete

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineIdentityGoogleRest.h, строка 206 · prototype

```
void FOnlineIdentityGoogle::OnExternalUILoginComplete(FUniqueNetIdPtr UniqueId,const int ControllerIndex,const FOnlineError & Error)
```

[Разбор связанной реализации](symbols-0556.md#sym-555011)

Комментарий исходника

```
Delegate fired when the call to ShowLoginUI completes
```

<a id="sym-555044"></a>

## FOnlineSubsystemGoogle::FOnlineSubsystemGoogle

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineSubsystemGoogleRest.cpp, строка 10 · function

```
FOnlineSubsystemGoogle::FOnlineSubsystemGoogle(FName InInstanceName)
```

Внешние ветви препроцессора по исходному тексту

```
#if USES_RESTFUL_GOOGLE
```

AST · строки 10–16

```
11 Инициализирует — : FOnlineSubsystemGoogleCommon(InInstanceName)
13 Записывает в bPlatformRequiresClientId значение true
14 Записывает в bPlatformAllowsClientIdOverride значение true
15 Записывает в bPlatformRequiresServerClientId значение false
```

<a id="sym-555045"></a>

## FOnlineSubsystemGoogle::~FOnlineSubsystemGoogle

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineSubsystemGoogleRest.cpp, строка 18 · function

```
FOnlineSubsystemGoogle::~FOnlineSubsystemGoogle()
```

Внешние ветви препроцессора по исходному тексту

```
#if USES_RESTFUL_GOOGLE
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-555046"></a>

## FOnlineSubsystemGoogle::Init

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineSubsystemGoogleRest.cpp, строка 22 · function

```
bool FOnlineSubsystemGoogle::Init()
```

Внешние ветви препроцессора по исходному тексту

```
#if USES_RESTFUL_GOOGLE
```

AST · строки 22–32

```
24 Если (FOnlineSubsystemGoogleCommon::Init())
26   Записывает в GoogleIdentity значение MakeShareable(new FOnlineIdentityGoogle(this))
27   Записывает в GoogleExternalUI значение MakeShareable(new FOnlineExternalUIGoogle(this))
28   Возвращает true
31 Возвращает false
```

<a id="sym-555047"></a>

## FOnlineSubsystemGoogle::Shutdown

Plugins/Online/OnlineSubsystemGoogle/Source/Private/Rest/OnlineSubsystemGoogleRest.cpp, строка 34 · function

```
bool FOnlineSubsystemGoogle::Shutdown()
```

Внешние ветви препроцессора по исходному тексту

```
#if USES_RESTFUL_GOOGLE
```

AST · строки 34–38

```
36 Вызывает UE_LOG_ONLINE(Display, TEXT("FOnlineSubsystemGoogle::Shutdown()"))
37 Возвращает FOnlineSubsystemGoogleCommon::Shutdown()
```

<a id="sym-555048"></a>

## FOnlineSubsystemGoogle::Init

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogle.h, строка 24 · prototype

```
bool FOnlineSubsystemGoogle::Init()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554775) · [вариант 2](symbols-0555.md#sym-554827) · [вариант 3](symbols-0556.md#sym-555046)

Комментарий исходника

```
FOnlineSubsystemGoogleCommon Interface
```

<a id="sym-555049"></a>

## FOnlineSubsystemGoogle::Shutdown

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogle.h, строка 25 · prototype

```
bool FOnlineSubsystemGoogle::Shutdown()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554776) · [вариант 2](symbols-0555.md#sym-554828) · [вариант 3](symbols-0556.md#sym-555047)

<a id="sym-555050"></a>

## FOnlineSubsystemGoogle::~FOnlineSubsystemGoogle

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogle.h, строка 32 · prototype

```
FOnlineSubsystemGoogle::~FOnlineSubsystemGoogle()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554774) · [вариант 2](symbols-0555.md#sym-554826) · [вариант 3](symbols-0556.md#sym-555045)

Комментарий исходника

```
Destructor
```

<a id="sym-555051"></a>

## FOnlineSubsystemGoogle::FOnlineSubsystemGoogle

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogle.h, строка 38 · prototype

```
FOnlineSubsystemGoogle::FOnlineSubsystemGoogle(FName InInstanceName)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0555.md#sym-554773) · [вариант 2](symbols-0555.md#sym-554825) · [вариант 3](symbols-0556.md#sym-555044)

<a id="sym-555052"></a>

## FGoogleAuthConfig::FGoogleAuthConfig

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleCommon.h, строка 20 · function

```
FGoogleAuthConfig::FGoogleAuthConfig()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-555053"></a>

## FOnlineSubsystemGoogleCommon::GetSessionInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleCommon.h, строка 39 · prototype

```
IOnlineSessionPtr FOnlineSubsystemGoogleCommon::GetSessionInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554934)

Комментарий исходника

```
IOnlineSubsystem Interface
```

<a id="sym-555054"></a>

## FOnlineSubsystemGoogleCommon::GetFriendsInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleCommon.h, строка 40 · prototype

```
IOnlineFriendsPtr FOnlineSubsystemGoogleCommon::GetFriendsInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554935)

<a id="sym-555055"></a>

## FOnlineSubsystemGoogleCommon::GetPartyInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleCommon.h, строка 41 · prototype

```
IOnlinePartyPtr FOnlineSubsystemGoogleCommon::GetPartyInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554936)

<a id="sym-555056"></a>

## FOnlineSubsystemGoogleCommon::GetGroupsInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleCommon.h, строка 42 · prototype

```
IOnlineGroupsPtr FOnlineSubsystemGoogleCommon::GetGroupsInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554937)

<a id="sym-555057"></a>

## FOnlineSubsystemGoogleCommon::GetSharedCloudInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleCommon.h, строка 43 · prototype

```
IOnlineSharedCloudPtr FOnlineSubsystemGoogleCommon::GetSharedCloudInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554938)

<a id="sym-555058"></a>

## FOnlineSubsystemGoogleCommon::GetUserCloudInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleCommon.h, строка 44 · prototype

```
IOnlineUserCloudPtr FOnlineSubsystemGoogleCommon::GetUserCloudInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554939)

<a id="sym-555059"></a>

## FOnlineSubsystemGoogleCommon::GetLeaderboardsInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleCommon.h, строка 45 · prototype

```
IOnlineLeaderboardsPtr FOnlineSubsystemGoogleCommon::GetLeaderboardsInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554940)

<a id="sym-555060"></a>

## FOnlineSubsystemGoogleCommon::GetVoiceInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleCommon.h, строка 46 · prototype

```
IOnlineVoicePtr FOnlineSubsystemGoogleCommon::GetVoiceInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554941)

<a id="sym-555061"></a>

## FOnlineSubsystemGoogleCommon::GetExternalUIInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleCommon.h, строка 47 · prototype

```
IOnlineExternalUIPtr FOnlineSubsystemGoogleCommon::GetExternalUIInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554942)

<a id="sym-555062"></a>

## FOnlineSubsystemGoogleCommon::GetTimeInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleCommon.h, строка 48 · prototype

```
IOnlineTimePtr FOnlineSubsystemGoogleCommon::GetTimeInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554943)

<a id="sym-555063"></a>

## FOnlineSubsystemGoogleCommon::GetIdentityInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleCommon.h, строка 49 · prototype

```
IOnlineIdentityPtr FOnlineSubsystemGoogleCommon::GetIdentityInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554944)

<a id="sym-555064"></a>

## FOnlineSubsystemGoogleCommon::GetTitleFileInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleCommon.h, строка 50 · prototype

```
IOnlineTitleFilePtr FOnlineSubsystemGoogleCommon::GetTitleFileInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554945)

<a id="sym-555065"></a>

## FOnlineSubsystemGoogleCommon::GetEntitlementsInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleCommon.h, строка 51 · prototype

```
IOnlineEntitlementsPtr FOnlineSubsystemGoogleCommon::GetEntitlementsInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554946)

<a id="sym-555066"></a>

## FOnlineSubsystemGoogleCommon::GetStoreV2Interface

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleCommon.h, строка 52 · function

```
IOnlineStoreV2Ptr FOnlineSubsystemGoogleCommon::GetStoreV2Interface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 52–52

```
52 Возвращает nullptr
```

<a id="sym-555067"></a>

## FOnlineSubsystemGoogleCommon::GetPurchaseInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleCommon.h, строка 53 · function

```
IOnlinePurchasePtr FOnlineSubsystemGoogleCommon::GetPurchaseInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 53–53

```
53 Возвращает nullptr
```

<a id="sym-555068"></a>

## FOnlineSubsystemGoogleCommon::GetEventsInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleCommon.h, строка 54 · prototype

```
IOnlineEventsPtr FOnlineSubsystemGoogleCommon::GetEventsInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554947)

<a id="sym-555069"></a>

## FOnlineSubsystemGoogleCommon::GetAchievementsInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleCommon.h, строка 55 · prototype

```
IOnlineAchievementsPtr FOnlineSubsystemGoogleCommon::GetAchievementsInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554948)

<a id="sym-555070"></a>

## FOnlineSubsystemGoogleCommon::GetSharingInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleCommon.h, строка 56 · prototype

```
IOnlineSharingPtr FOnlineSubsystemGoogleCommon::GetSharingInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554949)

<a id="sym-555071"></a>

## FOnlineSubsystemGoogleCommon::GetUserInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleCommon.h, строка 57 · prototype

```
IOnlineUserPtr FOnlineSubsystemGoogleCommon::GetUserInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554950)

<a id="sym-555072"></a>

## FOnlineSubsystemGoogleCommon::GetMessageInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleCommon.h, строка 58 · prototype

```
IOnlineMessagePtr FOnlineSubsystemGoogleCommon::GetMessageInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554951)

<a id="sym-555073"></a>

## FOnlineSubsystemGoogleCommon::GetPresenceInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleCommon.h, строка 59 · prototype

```
IOnlinePresencePtr FOnlineSubsystemGoogleCommon::GetPresenceInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554952)

<a id="sym-555074"></a>

## FOnlineSubsystemGoogleCommon::GetChatInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleCommon.h, строка 60 · prototype

```
IOnlineChatPtr FOnlineSubsystemGoogleCommon::GetChatInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554953)

<a id="sym-555075"></a>

## FOnlineSubsystemGoogleCommon::GetStatsInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleCommon.h, строка 61 · prototype

```
IOnlineStatsPtr FOnlineSubsystemGoogleCommon::GetStatsInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554954)

<a id="sym-555076"></a>

## FOnlineSubsystemGoogleCommon::GetTurnBasedInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleCommon.h, строка 62 · prototype

```
IOnlineTurnBasedPtr FOnlineSubsystemGoogleCommon::GetTurnBasedInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554955)

<a id="sym-555077"></a>

## FOnlineSubsystemGoogleCommon::GetTournamentInterface

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleCommon.h, строка 63 · prototype

```
IOnlineTournamentPtr FOnlineSubsystemGoogleCommon::GetTournamentInterface() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554956)

<a id="sym-555078"></a>

## FOnlineSubsystemGoogleCommon::GetOnlineServiceName

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleCommon.h, строка 64 · prototype

```
FText FOnlineSubsystemGoogleCommon::GetOnlineServiceName() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554957)

<a id="sym-555079"></a>

## FOnlineSubsystemGoogleCommon::Init

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleCommon.h, строка 65 · prototype

```
bool FOnlineSubsystemGoogleCommon::Init()
```

[Разбор связанной реализации](symbols-0555.md#sym-554928)

<a id="sym-555080"></a>

## FOnlineSubsystemGoogleCommon::Shutdown

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleCommon.h, строка 66 · prototype

```
bool FOnlineSubsystemGoogleCommon::Shutdown()
```

[Разбор связанной реализации](symbols-0555.md#sym-554929)

<a id="sym-555081"></a>

## FOnlineSubsystemGoogleCommon::GetAppId

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleCommon.h, строка 67 · prototype

```
FString FOnlineSubsystemGoogleCommon::GetAppId() const
```

[Разбор связанной реализации](symbols-0555.md#sym-554932)

<a id="sym-555082"></a>

## FOnlineSubsystemGoogleCommon::Exec

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleCommon.h, строка 68 · prototype

```
bool FOnlineSubsystemGoogleCommon::Exec(class UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0555.md#sym-554933)

<a id="sym-555083"></a>

## FOnlineSubsystemGoogleCommon::Tick

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleCommon.h, строка 72 · prototype

```
bool FOnlineSubsystemGoogleCommon::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0555.md#sym-554931)

<a id="sym-555084"></a>

## FOnlineSubsystemGoogleCommon::~FOnlineSubsystemGoogleCommon

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleCommon.h, строка 79 · prototype

```
FOnlineSubsystemGoogleCommon::~FOnlineSubsystemGoogleCommon()
```

[Разбор связанной реализации](symbols-0555.md#sym-554927)

Комментарий исходника

```
Destructor
```

<a id="sym-555085"></a>

## FOnlineSubsystemGoogleCommon::DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleCommon.h, строка 87 · prototype

```
FOnlineSubsystemGoogleCommon::DECLARE_DELEGATE_TwoParams(FGoogleConfigurationDelegate,const FString &,FGoogleAuthConfig &)
```

Явное объявление · строки 87–87

```
Объявляет одноадресный делегат. Аргументы объявления — (FGoogleConfigurationDelegate,const FString &,FGoogleAuthConfig &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-555086"></a>

## FOnlineSubsystemGoogleCommon::GetConfigurationDelegate

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleCommon.h, строка 88 · prototype

```
FOnlineSubsystemGoogleCommon::FGoogleConfigurationDelegate & FOnlineSubsystemGoogleCommon::GetConfigurationDelegate()
```

[Разбор связанной реализации](symbols-0555.md#sym-554930)

<a id="sym-555087"></a>

## FOnlineSubsystemGoogleCommon::FOnlineSubsystemGoogleCommon

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleCommon.h, строка 94 · prototype

```
FOnlineSubsystemGoogleCommon::FOnlineSubsystemGoogleCommon(FName InInstanceName)
```

[Разбор связанной реализации](symbols-0555.md#sym-554926)

<a id="sym-555088"></a>

## FOnlineSubsystemGoogleCommon::GetClientId

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleCommon.h, строка 97 · function

```
FString FOnlineSubsystemGoogleCommon::GetClientId() const
```

AST · строки 97–97

```
97 Возвращает ClientId
```

<a id="sym-555089"></a>

## FOnlineSubsystemGoogleCommon::GetServerClientId

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleCommon.h, строка 100 · function

```
FString FOnlineSubsystemGoogleCommon::GetServerClientId() const
```

AST · строки 100–100

```
100 Возвращает ServerClientId
```

<a id="sym-555090"></a>

## FOnlineSubsystemGoogleModule::StartupModule

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleModule.h, строка 24 · prototype

```
void FOnlineSubsystemGoogleModule::StartupModule()
```

[Разбор связанной реализации](symbols-0555.md#sym-554962)

<a id="sym-555091"></a>

## FOnlineSubsystemGoogleModule::ShutdownModule

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleModule.h, строка 25 · prototype

```
void FOnlineSubsystemGoogleModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0555.md#sym-554963)

<a id="sym-555092"></a>

## FOnlineSubsystemGoogleModule::SupportsDynamicReloading

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleModule.h, строка 26 · function

```
bool FOnlineSubsystemGoogleModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–29

```
28 Возвращает false
```

<a id="sym-555093"></a>

## FOnlineSubsystemGoogleModule::SupportsAutomaticShutdown

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleModule.h, строка 30 · function

```
bool FOnlineSubsystemGoogleModule::SupportsAutomaticShutdown()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–33

```
32 Возвращает false
```

<a id="sym-555094"></a>

## FOnlineSubsystemGoogleModule::FOnlineSubsystemGoogleModule

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleModule.h, строка 40 · function

```
FOnlineSubsystemGoogleModule::FOnlineSubsystemGoogleModule()
```

AST · строки 40–42

```
40 Инициализирует — : GoogleFactory(nullptr)
42 Пустое тело функции.
```

<a id="sym-555095"></a>

## FOnlineSubsystemGoogleModule::~FOnlineSubsystemGoogleModule

Plugins/Online/OnlineSubsystemGoogle/Source/Public/OnlineSubsystemGoogleModule.h, строка 47 · function

```
FOnlineSubsystemGoogleModule::~FOnlineSubsystemGoogleModule()
```

AST · строки 47–48

```
48 Пустое тело функции.
```

<a id="sym-555096"></a>

## FNboSerializeToBufferNull::FNboSerializeToBufferNull

Plugins/Online/OnlineSubsystemNull/Source/Private/NboSerializerNull.h, строка 15 · function

```
FNboSerializeToBufferNull::FNboSerializeToBufferNull()
```

AST · строки 15–18

```
15 Инициализирует — : FNboSerializeToBufferOSS(512)
17 Пустое тело функции.
```

<a id="sym-555097"></a>

## FNboSerializeToBufferNull::FNboSerializeToBufferNull

Plugins/Online/OnlineSubsystemNull/Source/Private/NboSerializerNull.h, строка 21 · function

```
FNboSerializeToBufferNull::FNboSerializeToBufferNull(uint32 Size)
```

AST · строки 21–24

```
21 Инициализирует — : FNboSerializeToBufferOSS(Size)
23 Пустое тело функции.
```

<a id="sym-555098"></a>

## operator <<

Plugins/Online/OnlineSubsystemNull/Source/Private/NboSerializerNull.h, строка 29 · function

```
FNboSerializeToBufferNull & operator <<(FNboSerializeToBufferNull & Ar,const FOnlineSessionInfoNull & SessionInfo)
```

Границы Ctags · строки 29–36

```
31 Вызывает check(SessionInfo.HostAddr.IsValid())
33 Операция — Ar << *SessionInfo.SessionId
34 Операция — ((FNboSerializeToBuffer&)Ar) << *SessionInfo.HostAddr
35 Возвращает Ar
```

<a id="sym-555099"></a>

## operator <<

Plugins/Online/OnlineSubsystemNull/Source/Private/NboSerializerNull.h, строка 41 · function

```
FNboSerializeToBufferNull & operator <<(FNboSerializeToBufferNull & Ar,const FUniqueNetIdNull & UniqueId)
```

Границы Ctags · строки 41–45

```
43 Операция — ((FNboSerializeToBuffer&)Ar) << UniqueId.UniqueNetIdStr
44 Возвращает Ar
```

<a id="sym-555100"></a>

## FNboSerializeFromBufferNull::FNboSerializeFromBufferNull

Plugins/Online/OnlineSubsystemNull/Source/Private/NboSerializerNull.h, строка 57 · function

```
FNboSerializeFromBufferNull::FNboSerializeFromBufferNull(uint8 * Packet,int32 Length)
```

AST · строки 57–60

```
57 Инициализирует — : FNboSerializeFromBufferOSS(Packet,Length)
59 Пустое тело функции.
```

<a id="sym-555101"></a>

## operator >>

Plugins/Online/OnlineSubsystemNull/Source/Private/NboSerializerNull.h, строка 65 · function

```
FNboSerializeFromBufferNull & operator >>(FNboSerializeFromBufferNull & Ar,FOnlineSessionInfoNull & SessionInfo)
```

Границы Ctags · строки 65–73

```
67 Вызывает check(SessionInfo.HostAddr.IsValid())
69 Записывает в SessionInfo.SessionId значение FUniqueNetIdNull::Create()
70 Операция — Ar >> const_cast<FUniqueNetIdNull&>(*SessionInfo.SessionId)
71 Операция — Ar >> *SessionInfo.HostAddr
72 Возвращает Ar
```

<a id="sym-555102"></a>

## operator >>

Plugins/Online/OnlineSubsystemNull/Source/Private/NboSerializerNull.h, строка 78 · function

```
FNboSerializeFromBufferNull & operator >>(FNboSerializeFromBufferNull & Ar,FUniqueNetIdNull & UniqueId)
```

Границы Ctags · строки 78–82

```
80 Операция — Ar >> UniqueId.UniqueNetIdStr
81 Возвращает Ar
```

<a id="sym-555103"></a>

## FOnlineAchievementsNull::FOnlineAchievementsNull

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineAchievementsInterfaceNull.cpp, строка 7 · function

```
FOnlineAchievementsNull::FOnlineAchievementsNull(class FOnlineSubsystemNull * InSubsystem)
```

AST · строки 7–11

```
8 Инициализирует — : NullSubsystem(InSubsystem)
10 Вызывает check(NullSubsystem)
```

<a id="sym-555104"></a>

## FOnlineAchievementsNull::ReadAchievementsFromConfig

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineAchievementsInterfaceNull.cpp, строка 13 · function

```
bool FOnlineAchievementsNull::ReadAchievementsFromConfig()
```

AST · строки 13–22

```
15 Если (Achievements.Num() > 0)
17   Возвращает true
20 Объявляет — NullAchievementsConfig Config;
21 Возвращает Config.ReadAchievements(Achievements)
```

<a id="sym-555105"></a>

## FOnlineAchievementsNull::WriteAchievements

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineAchievementsInterfaceNull.cpp, строка 24 · function

```
void FOnlineAchievementsNull::WriteAchievements(const FUniqueNetId & PlayerId,FOnlineAchievementsWriteRef & WriteObject,const FOnAchievementsWrittenDelegate & Delegate)
```

AST · строки 24–60

```
26 Если (!ReadAchievementsFromConfig())
29   Записывает в WriteObject->WriteState значение EOnlineAsyncTaskState::Failed
30   Вызывает Delegate.ExecuteIfBound(PlayerId, false)
31   Завершает вызов без значения
34 Объявляет — const TArray<FOnlineAchievement> * PlayerAch = PlayerAchievements.Find(PlayerId.AsShared());
35 Если (NULL == PlayerAch)
38   Записывает в WriteObject->WriteState значение EOnlineAsyncTaskState::Failed
39   Вызывает Delegate.ExecuteIfBound(PlayerId, false)
40   Завершает вызов без значения
44 Объявляет — const int32 AchNum = PlayerAch->Num();
45 Цикл — for (FStatPropertyArray::TConstIterator It(WriteObject->Properties); It; ++It)
47   Объявляет — const FString AchievementId = It.Key();
48   Цикл — for (int32 AchIdx = 0; AchIdx < AchNum; ++AchIdx)
50     Если ((*PlayerAch)[ AchIdx ].Id == AchievementId)
52       Вызывает TriggerOnAchievementUnlockedDelegates(PlayerId, AchievementId)
53       Выходит из ближайшего цикла или switch — break;
58 Записывает в WriteObject->WriteState значение EOnlineAsyncTaskState::Done
59 Вызывает Delegate.ExecuteIfBound(PlayerId, true)
```

<a id="sym-555106"></a>

## FOnlineAchievementsNull::QueryAchievements

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineAchievementsInterfaceNull.cpp, строка 62 · function

```
void FOnlineAchievementsNull::QueryAchievements(const FUniqueNetId & PlayerId,const FOnQueryAchievementsCompleteDelegate & Delegate)
```

AST · строки 62–86

```
64 Если (!ReadAchievementsFromConfig())
67   Вызывает Delegate.ExecuteIfBound(PlayerId, false)
68   Завершает вызов без значения
71 Если (!PlayerAchievements.Find(PlayerId.AsShared()))
74   Объявляет — TArray<FOnlineAchievement> AchievementsForPlayer;
75   Объявляет — const int32 AchNum = Achievements.Num();
77   Цикл — for (int32 AchIdx = 0; AchIdx < AchNum; ++AchIdx)
79     Вызывает AchievementsForPlayer.Add( Achievements[ AchIdx ] )
82   Вызывает PlayerAchievements.Add(PlayerId.AsShared(), AchievementsForPlayer)
85 Вызывает Delegate.ExecuteIfBound(PlayerId, true)
```

<a id="sym-555107"></a>

## FOnlineAchievementsNull::QueryAchievementDescriptions

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineAchievementsInterfaceNull.cpp, строка 88 · function

```
void FOnlineAchievementsNull::QueryAchievementDescriptions(const FUniqueNetId & PlayerId,const FOnQueryAchievementsCompleteDelegate & Delegate)
```

AST · строки 88–109

```
90 Если (!ReadAchievementsFromConfig())
93   Вызывает Delegate.ExecuteIfBound(PlayerId, false)
94   Завершает вызов без значения
97 Если (AchievementDescriptions.Num() == 0)
99   Объявляет — const int32 AchNum = Achievements.Num();
100   Цикл — for (int32 AchIdx = 0; AchIdx < AchNum; ++AchIdx)
102     Вызывает AchievementDescriptions.Add(Achievements[AchIdx].Id, Achievements[AchIdx])
105   Вызывает check(AchievementDescriptions.Num() > 0)
108 Вызывает Delegate.ExecuteIfBound(PlayerId, true)
```

<a id="sym-555108"></a>

## FOnlineAchievementsNull::GetCachedAchievement

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineAchievementsInterfaceNull.cpp, строка 111 · function

```
EOnlineCachedResult::Type FOnlineAchievementsNull::GetCachedAchievement(const FUniqueNetId & PlayerId,const FString & AchievementId,FOnlineAchievement & OutAchievement)
```

AST · строки 111–138

```
113 Если (!ReadAchievementsFromConfig())
116   Возвращает EOnlineCachedResult::NotFound
119 Объявляет — const TArray<FOnlineAchievement> * PlayerAch = PlayerAchievements.Find(PlayerId.AsShared());
120 Если (NULL == PlayerAch)
123   Возвращает EOnlineCachedResult::NotFound
126 Объявляет — const int32 AchNum = PlayerAch->Num();
127 Цикл — for (int32 AchIdx = 0; AchIdx < AchNum; ++AchIdx)
129   Если ((*PlayerAch)[ AchIdx ].Id == AchievementId)
131     Записывает в OutAchievement значение (*PlayerAch)[ AchIdx ]
132     Возвращает EOnlineCachedResult::Success
137 Возвращает EOnlineCachedResult::NotFound
```

<a id="sym-555109"></a>

## FOnlineAchievementsNull::GetCachedAchievements

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineAchievementsInterfaceNull.cpp, строка 140 · function

```
EOnlineCachedResult::Type FOnlineAchievementsNull::GetCachedAchievements(const FUniqueNetId & PlayerId,TArray<FOnlineAchievement> & OutAchievements)
```

AST · строки 140–157

```
142 Если (!ReadAchievementsFromConfig())
145   Возвращает EOnlineCachedResult::NotFound
148 Объявляет — const TArray<FOnlineAchievement> * PlayerAch = PlayerAchievements.Find(PlayerId.AsShared());
149 Если (NULL == PlayerAch)
152   Возвращает EOnlineCachedResult::NotFound
155 Записывает в OutAchievements значение *PlayerAch
156 Возвращает EOnlineCachedResult::Success
```

<a id="sym-555110"></a>

## FOnlineAchievementsNull::GetCachedAchievementDescription

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineAchievementsInterfaceNull.cpp, строка 159 · function

```
EOnlineCachedResult::Type FOnlineAchievementsNull::GetCachedAchievementDescription(const FString & AchievementId,FOnlineAchievementDesc & OutAchievementDesc)
```

AST · строки 159–182

```
161 Если (!ReadAchievementsFromConfig())
164   Возвращает EOnlineCachedResult::NotFound
167 Если (AchievementDescriptions.Num() == 0 )
170   Возвращает EOnlineCachedResult::NotFound
173 Объявляет — FOnlineAchievementDesc * AchDesc = AchievementDescriptions.Find(AchievementId);
174 Если (NULL == AchDesc)
177   Возвращает EOnlineCachedResult::NotFound
180 Записывает в OutAchievementDesc значение *AchDesc
181 Возвращает EOnlineCachedResult::Success
```

<a id="sym-555111"></a>

## FOnlineAchievementsNull::ResetAchievements

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineAchievementsInterfaceNull.cpp, строка 185 · function

```
bool FOnlineAchievementsNull::ResetAchievements(const FUniqueNetId & PlayerId)
```

AST · строки 185–210

```
187 Если (!ReadAchievementsFromConfig())
190   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("No achievements have been configured"))
191   Возвращает false
194 Объявляет — TArray<FOnlineAchievement> * PlayerAch = PlayerAchievements.Find(PlayerId.AsShared());
195 Если (NULL == PlayerAch)
198   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("Could not find achievements for player %s"), *PlayerId.ToString())
199   Возвращает false
203 Объявляет — const int32 AchNum = PlayerAch->Num();
204 Цикл — for (int32 AchIdx = 0; AchIdx < AchNum; ++AchIdx)
206   Записывает в (*PlayerAch)[ AchIdx ].Progress значение 0.0
209 Возвращает true
```

<a id="sym-555112"></a>

## FOnlineAchievementsNull::NullAchievementsConfig::NullAchievementsConfig

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineAchievementsInterfaceNull.h, строка 29 · function

```
FOnlineAchievementsNull::NullAchievementsConfig::NullAchievementsConfig()
```

AST · строки 29–33

```
30 Инициализирует — : IniName(GEngineIni) , SectionName(TEXT("OnlineSubsystemNull"))
32 Пустое тело функции.
```

<a id="sym-555113"></a>

## FOnlineAchievementsNull::NullAchievementsConfig::GetKey

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineAchievementsInterfaceNull.h, строка 36 · function

```
FString FOnlineAchievementsNull::NullAchievementsConfig::GetKey(const FString & KeyName)
```

AST · строки 36–44

```
38 Объявляет — FString Result;
39 Если (!GConfig->GetString(*SectionName, *KeyName, Result, IniName))
41   Возвращает TEXT("")
43 Возвращает Result
```

<a id="sym-555114"></a>

## FOnlineAchievementsNull::NullAchievementsConfig::ReadAchievements

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineAchievementsInterfaceNull.h, строка 46 · function

```
bool FOnlineAchievementsNull::NullAchievementsConfig::ReadAchievements(TArray<FOnlineAchievementNull> & OutArray)
```

AST · строки 46–73

```
48 Вызывает OutArray.Empty()
49 Объявляет — int NumAchievements = 0;
51 Цикл — for(;;++NumAchievements)
53   Объявляет — FString Id = GetKey(FString::Printf(TEXT("Achievement_%d_Id"), NumAchievements));
54   Если (Id.IsEmpty())
56     Выходит из ближайшего цикла или switch — break;
59   Объявляет — FOnlineAchievementNull NewAch;
60   Записывает в NewAch.Id значение Id
61   Записывает в NewAch.Progress значение 0.0
63   Записывает в NewAch.bIsHidden значение GetKey(FString::Printf(TEXT("Achievement_%d_bIsHidden"), NumAchievements)) == TEXT("true")
65   Записывает в NewAch.Title значение FText::FromString(GetKey(FString::Printf(TEXT("Achievement_%d_Title"), NumAchievements)))
66   Записывает в NewAch.LockedDesc значение FText::FromString(GetKey(FString::Printf(TEXT("Achievement_%d_LockedDesc"), NumAchievements)))
67   Записывает в NewAch.UnlockedDesc значение FText::FromString(GetKey(FString::Printf(TEXT("Achievement_%d_UnlockedDesc"), NumAchievements)))
69   Вызывает OutArray.Add(NewAch)
72 Возвращает NumAchievements > 0
```

<a id="sym-555115"></a>

## FOnlineAchievementsNull::FOnlineAchievementsNull

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineAchievementsInterfaceNull.h, строка 86 · function

```
FOnlineAchievementsNull::FOnlineAchievementsNull()
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-555116"></a>

## FOnlineAchievementsNull::ReadAchievementsFromConfig

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineAchievementsInterfaceNull.h, строка 98 · prototype

```
bool FOnlineAchievementsNull::ReadAchievementsFromConfig()
```

[Разбор связанной реализации](symbols-0556.md#sym-555104)

Комментарий исходника

```
Initializes achievements from config. Returns true if there is at least one achievement
```

<a id="sym-555117"></a>

## FOnlineAchievementsNull::FOnlineAchievementsNull

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineAchievementsInterfaceNull.h, строка 107 · prototype

```
FOnlineAchievementsNull::FOnlineAchievementsNull(class FOnlineSubsystemNull * InSubsystem)
```

[Разбор связанной реализации](symbols-0556.md#sym-555103)

Комментарий исходника

```
Constructor

@param InSubsystem - A reference to the owning subsystem
```

<a id="sym-555118"></a>

## FOnlineAchievementsNull::~FOnlineAchievementsNull

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineAchievementsInterfaceNull.h, строка 112 · prototype

```
FOnlineAchievementsNull::~FOnlineAchievementsNull()
```

Явное объявление · строки 112–112

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-555119"></a>

## FOnlineAchievementsNull::WriteAchievements

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineAchievementsInterfaceNull.h, строка 115 · prototype

```
void FOnlineAchievementsNull::WriteAchievements(const FUniqueNetId & PlayerId,FOnlineAchievementsWriteRef & WriteObject,const FOnAchievementsWrittenDelegate & Delegate=FOnAchievementsWrittenDelegate ())
```

[Разбор связанной реализации](symbols-0556.md#sym-555105)

Комментарий исходника

```
~ Begin IOnlineAchievements Interface
```

<a id="sym-555120"></a>

## FOnlineAchievementsNull::QueryAchievements

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineAchievementsInterfaceNull.h, строка 116 · prototype

```
void FOnlineAchievementsNull::QueryAchievements(const FUniqueNetId & PlayerId,const FOnQueryAchievementsCompleteDelegate & Delegate=FOnQueryAchievementsCompleteDelegate ())
```

[Разбор связанной реализации](symbols-0556.md#sym-555106)

<a id="sym-555121"></a>

## FOnlineAchievementsNull::QueryAchievementDescriptions

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineAchievementsInterfaceNull.h, строка 117 · prototype

```
void FOnlineAchievementsNull::QueryAchievementDescriptions(const FUniqueNetId & PlayerId,const FOnQueryAchievementsCompleteDelegate & Delegate=FOnQueryAchievementsCompleteDelegate ())
```

[Разбор связанной реализации](symbols-0556.md#sym-555107)

<a id="sym-555122"></a>

## FOnlineAchievementsNull::GetCachedAchievement

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineAchievementsInterfaceNull.h, строка 118 · prototype

```
EOnlineCachedResult::Type FOnlineAchievementsNull::GetCachedAchievement(const FUniqueNetId & PlayerId,const FString & AchievementId,FOnlineAchievement & OutAchievement)
```

[Разбор связанной реализации](symbols-0556.md#sym-555108)

<a id="sym-555123"></a>

## FOnlineAchievementsNull::GetCachedAchievements

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineAchievementsInterfaceNull.h, строка 119 · prototype

```
EOnlineCachedResult::Type FOnlineAchievementsNull::GetCachedAchievements(const FUniqueNetId & PlayerId,TArray<FOnlineAchievement> & OutAchievements)
```

[Разбор связанной реализации](symbols-0556.md#sym-555109)

<a id="sym-555124"></a>

## FOnlineAchievementsNull::GetCachedAchievementDescription

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineAchievementsInterfaceNull.h, строка 120 · prototype

```
EOnlineCachedResult::Type FOnlineAchievementsNull::GetCachedAchievementDescription(const FString & AchievementId,FOnlineAchievementDesc & OutAchievementDesc)
```

[Разбор связанной реализации](symbols-0556.md#sym-555110)

<a id="sym-555125"></a>

## FOnlineAchievementsNull::ResetAchievements

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineAchievementsInterfaceNull.h, строка 122 · prototype

```
bool FOnlineAchievementsNull::ResetAchievements(const FUniqueNetId & PlayerId)
```

[Разбор связанной реализации](symbols-0556.md#sym-555111)

<a id="sym-555126"></a>

## FOnlineAsyncTaskManagerNull::OnlineTick

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineAsyncTaskManagerNull.cpp, строка 5 · function

```
void FOnlineAsyncTaskManagerNull::OnlineTick()
```

AST · строки 5–9

```
7 Вызывает check(NullSubsystem)
8 Вызывает check(FPlatformTLS::GetCurrentThreadId() == OnlineThreadId || !FPlatformProcess::SupportsMultithreading())
```

<a id="sym-555127"></a>

## FOnlineAsyncTaskManagerNull::FOnlineAsyncTaskManagerNull

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineAsyncTaskManagerNull.h, строка 19 · function

```
FOnlineAsyncTaskManagerNull::FOnlineAsyncTaskManagerNull(class FOnlineSubsystemNull * InOnlineSubsystem)
```

AST · строки 19–22

```
20 Инициализирует — : NullSubsystem(InOnlineSubsystem)
21 Пустое тело функции.
```

<a id="sym-555128"></a>

## FOnlineAsyncTaskManagerNull::~FOnlineAsyncTaskManagerNull

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineAsyncTaskManagerNull.h, строка 24 · prototype

```
FOnlineAsyncTaskManagerNull::~FOnlineAsyncTaskManagerNull()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-555129"></a>

## FOnlineAsyncTaskManagerNull::OnlineTick

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineAsyncTaskManagerNull.h, строка 27 · prototype

```
void FOnlineAsyncTaskManagerNull::OnlineTick()
```

[Разбор связанной реализации](symbols-0556.md#sym-555126)

Комментарий исходника

```
FOnlineAsyncTaskManager
```

<a id="sym-555130"></a>

## FOnlineExternalUINull::FOnlineExternalUINull

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineExternalUINull.cpp, строка 7 · function

```
FOnlineExternalUINull::FOnlineExternalUINull(FOnlineSubsystemNull * InSubsystem)
```

AST · строки 7–11

```
8 Инициализирует — : NullSubsystem(InSubsystem)
9 Пустое тело функции.
```

<a id="sym-555131"></a>

## FOnlineExternalUINull::~FOnlineExternalUINull

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineExternalUINull.cpp, строка 13 · function

```
FOnlineExternalUINull::~FOnlineExternalUINull()
```

AST · строки 13–16

```
14 Пустое тело функции.
```

<a id="sym-555132"></a>

## FOnlineExternalUINull::ShowLoginUI

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineExternalUINull.cpp, строка 18 · function

```
bool FOnlineExternalUINull::ShowLoginUI(const int ControllerIndex,bool bShowOnlineOnly,bool bShowSkipButton,const FOnLoginUIClosedDelegate & Delegate)
```

AST · строки 18–39

```
20 Вызывает NullSubsystem->ExecuteNextTick([this, ControllerIndex, Delegate]() { // Just call identity login, possibly with a different user than initially int32 NewUserIndex = ControllerIndex; if (FOnlineSubsystemNull::bForceShowLoginUIUserChange) { NewUserIndex++; } FOnlineIdentityNullPtr IdentityInt = StaticCastSharedPtr<FOnlineIdentityNull>(NullSubsystem->GetIdentityInterface()); if (IdentityInt.IsValid()) { FOnLoginCompleteDelegate CompletionDelegate; CompletionDelegate = FOnLoginCompleteDelegate::CreateRaw(this, &FOnlineExternalUINull::OnIdentityLoginComplete, Delegate); IdentityInt->LoginInternal(NewUserIndex, FOnlineAccountCredentials(TEXT("ShowLoginUI"), TEXT("DummyUser"), TEXT("DummyId")), CompletionDelegate); } })
38 Возвращает true
```

<a id="sym-555133"></a>

## FOnlineExternalUINull::ShowLoginUI::__anonb74e46c40102

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineExternalUINull.cpp, строка 21 · function

```
FOnlineExternalUINull::ShowLoginUI::__anonb74e46c40102()
```

Лямбда AST · строки 21–36

```
20 Захват лямбды — [this, ControllerIndex, Delegate]
23 Объявляет — int32 NewUserIndex = ControllerIndex;
24 Если (FOnlineSubsystemNull::bForceShowLoginUIUserChange)
26   Операция — NewUserIndex++
29 Объявляет — FOnlineIdentityNullPtr IdentityInt = StaticCastSharedPtr<FOnlineIdentityNull>(NullSubsystem->GetIdentityInterface());
30 Если (IdentityInt.IsValid())
32   Объявляет — FOnLoginCompleteDelegate CompletionDelegate;
33   Записывает в CompletionDelegate значение FOnLoginCompleteDelegate::CreateRaw(this, &FOnlineExternalUINull::OnIdentityLoginComplete, Delegate)
34   Вызывает IdentityInt->LoginInternal(NewUserIndex, FOnlineAccountCredentials(TEXT("ShowLoginUI"), TEXT("DummyUser"), TEXT("DummyId")), CompletionDelegate)
```

<a id="sym-555134"></a>

## FOnlineExternalUINull::OnIdentityLoginComplete

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineExternalUINull.cpp, строка 41 · function

```
void FOnlineExternalUINull::OnIdentityLoginComplete(int32 LocalUserNum,bool bWasSuccessful,const FUniqueNetId & UserId,const FString & Error,FOnLoginUIClosedDelegate Delegate)
```

AST · строки 41–48

```
43 Объявляет — FUniqueNetIdPtr StrongUserId = UserId.AsShared();
44 Вызывает NullSubsystem->ExecuteNextTick([StrongUserId, LocalUserNum, bWasSuccessful, Delegate]() { Delegate.ExecuteIfBound(StrongUserId, LocalUserNum, FOnlineError(bWasSuccessful)); })
```

<a id="sym-555135"></a>

## FOnlineExternalUINull::OnIdentityLoginComplete::__anonb74e46c40202

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineExternalUINull.cpp, строка 45 · function

```
FOnlineExternalUINull::OnIdentityLoginComplete::__anonb74e46c40202()
```

Лямбда AST · строки 45–47

```
44 Захват лямбды — [StrongUserId, LocalUserNum, bWasSuccessful, Delegate]
46 Вызывает Delegate.ExecuteIfBound(StrongUserId, LocalUserNum, FOnlineError(bWasSuccessful))
```

<a id="sym-555136"></a>

## FOnlineExternalUINull::ShowAccountCreationUI

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineExternalUINull.cpp, строка 50 · function

```
bool FOnlineExternalUINull::ShowAccountCreationUI(const int ControllerIndex,const FOnAccountCreationUIClosedDelegate & Delegate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 50–53

```
52 Возвращает false
```

<a id="sym-555137"></a>

## FOnlineExternalUINull::ShowFriendsUI

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineExternalUINull.cpp, строка 55 · function

```
bool FOnlineExternalUINull::ShowFriendsUI(int32 LocalUserNum)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 55–58

```
57 Возвращает false
```

<a id="sym-555138"></a>

## FOnlineExternalUINull::ShowInviteUI

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineExternalUINull.cpp, строка 60 · function

```
bool FOnlineExternalUINull::ShowInviteUI(int32 LocalUserNum,FName SessionName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 60–63

```
62 Возвращает false
```

<a id="sym-555139"></a>

## FOnlineExternalUINull::ShowAchievementsUI

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineExternalUINull.cpp, строка 65 · function

```
bool FOnlineExternalUINull::ShowAchievementsUI(int32 LocalUserNum)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 65–68

```
67 Возвращает false
```

<a id="sym-555140"></a>

## FOnlineExternalUINull::ShowLeaderboardUI

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineExternalUINull.cpp, строка 70 · function

```
bool FOnlineExternalUINull::ShowLeaderboardUI(const FString & LeaderboardName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 70–73

```
72 Возвращает false
```

<a id="sym-555141"></a>

## FOnlineExternalUINull::ShowWebURL

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineExternalUINull.cpp, строка 75 · function

```
bool FOnlineExternalUINull::ShowWebURL(const FString & Url,const FShowWebUrlParams & ShowParams,const FOnShowWebUrlClosedDelegate & Delegate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 75–78

```
77 Возвращает false
```

<a id="sym-555142"></a>

## FOnlineExternalUINull::CloseWebURL

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineExternalUINull.cpp, строка 80 · function

```
bool FOnlineExternalUINull::CloseWebURL()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 80–83

```
82 Возвращает false
```

<a id="sym-555143"></a>

## FOnlineExternalUINull::ShowAccountUpgradeUI

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineExternalUINull.cpp, строка 85 · function

```
bool FOnlineExternalUINull::ShowAccountUpgradeUI(const FUniqueNetId & UniqueId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 85–88

```
87 Возвращает false
```

<a id="sym-555144"></a>

## FOnlineExternalUINull::ShowStoreUI

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineExternalUINull.cpp, строка 90 · function

```
bool FOnlineExternalUINull::ShowStoreUI(int32 LocalUserNum,const FShowStoreParams & ShowParams,const FOnShowStoreUIClosedDelegate & Delegate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 90–93

```
92 Возвращает false
```

<a id="sym-555145"></a>

## FOnlineExternalUINull::ShowSendMessageUI

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineExternalUINull.cpp, строка 95 · function

```
bool FOnlineExternalUINull::ShowSendMessageUI(int32 LocalUserNum,const FShowSendMessageParams & ShowParams,const FOnShowSendMessageUIClosedDelegate & Delegate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 95–98

```
97 Возвращает false
```

<a id="sym-555146"></a>

## FOnlineExternalUINull::ShowProfileUI

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineExternalUINull.cpp, строка 100 · function

```
bool FOnlineExternalUINull::ShowProfileUI(const FUniqueNetId & Requestor,const FUniqueNetId & Requestee,const FOnProfileUIClosedDelegate & Delegate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 100–103

```
102 Возвращает false
```

<a id="sym-555147"></a>

## FOnlineExternalUINull::FOnlineExternalUINull

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineExternalUINull.h, строка 24 · prototype

```
FOnlineExternalUINull::FOnlineExternalUINull(FOnlineSubsystemNull * InSubsystem)
```

[Разбор связанной реализации](symbols-0556.md#sym-555130)

Комментарий исходника

```
Constructor
@param InSubsystem The owner of this external UI interface.
```

<a id="sym-555148"></a>

## FOnlineExternalUINull::~FOnlineExternalUINull

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineExternalUINull.h, строка 29 · prototype

```
FOnlineExternalUINull::~FOnlineExternalUINull()
```

[Разбор связанной реализации](symbols-0556.md#sym-555131)

Комментарий исходника

```
Destructor.
```

<a id="sym-555149"></a>

## FOnlineExternalUINull::ShowLoginUI

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineExternalUINull.h, строка 32 · prototype

```
bool FOnlineExternalUINull::ShowLoginUI(const int ControllerIndex,bool bShowOnlineOnly,bool bShowSkipButton,const FOnLoginUIClosedDelegate & Delegate=FOnLoginUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0556.md#sym-555132)

Комментарий исходника

```
IOnlineExternalUI
```

<a id="sym-555150"></a>

## FOnlineExternalUINull::ShowAccountCreationUI

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineExternalUINull.h, строка 33 · prototype

```
bool FOnlineExternalUINull::ShowAccountCreationUI(const int ControllerIndex,const FOnAccountCreationUIClosedDelegate & Delegate=FOnAccountCreationUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0556.md#sym-555136)

<a id="sym-555151"></a>

## FOnlineExternalUINull::ShowFriendsUI

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineExternalUINull.h, строка 34 · prototype

```
bool FOnlineExternalUINull::ShowFriendsUI(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0556.md#sym-555137)

<a id="sym-555152"></a>

## FOnlineExternalUINull::ShowInviteUI

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineExternalUINull.h, строка 35 · prototype

```
bool FOnlineExternalUINull::ShowInviteUI(int32 LocalUserNum,FName SessionName=NAME_GameSession)
```

[Разбор связанной реализации](symbols-0556.md#sym-555138)

<a id="sym-555153"></a>

## FOnlineExternalUINull::ShowAchievementsUI

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineExternalUINull.h, строка 36 · prototype

```
bool FOnlineExternalUINull::ShowAchievementsUI(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0556.md#sym-555139)

<a id="sym-555154"></a>

## FOnlineExternalUINull::ShowLeaderboardUI

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineExternalUINull.h, строка 37 · prototype

```
bool FOnlineExternalUINull::ShowLeaderboardUI(const FString & LeaderboardName)
```

[Разбор связанной реализации](symbols-0556.md#sym-555140)

<a id="sym-555155"></a>

## FOnlineExternalUINull::ShowWebURL

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineExternalUINull.h, строка 38 · prototype

```
bool FOnlineExternalUINull::ShowWebURL(const FString & Url,const FShowWebUrlParams & ShowParams,const FOnShowWebUrlClosedDelegate & Delegate=FOnShowWebUrlClosedDelegate ())
```

[Разбор связанной реализации](symbols-0556.md#sym-555141)

<a id="sym-555156"></a>

## FOnlineExternalUINull::CloseWebURL

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineExternalUINull.h, строка 39 · prototype

```
bool FOnlineExternalUINull::CloseWebURL()
```

[Разбор связанной реализации](symbols-0556.md#sym-555142)

<a id="sym-555157"></a>

## FOnlineExternalUINull::ShowProfileUI

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineExternalUINull.h, строка 40 · prototype

```
bool FOnlineExternalUINull::ShowProfileUI(const FUniqueNetId & Requestor,const FUniqueNetId & Requestee,const FOnProfileUIClosedDelegate & Delegate=FOnProfileUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0556.md#sym-555146)

<a id="sym-555158"></a>

## FOnlineExternalUINull::ShowAccountUpgradeUI

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineExternalUINull.h, строка 41 · prototype

```
bool FOnlineExternalUINull::ShowAccountUpgradeUI(const FUniqueNetId & UniqueId)
```

[Разбор связанной реализации](symbols-0556.md#sym-555143)

<a id="sym-555159"></a>

## FOnlineExternalUINull::ShowStoreUI

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineExternalUINull.h, строка 42 · prototype

```
bool FOnlineExternalUINull::ShowStoreUI(int32 LocalUserNum,const FShowStoreParams & ShowParams,const FOnShowStoreUIClosedDelegate & Delegate=FOnShowStoreUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0556.md#sym-555144)

<a id="sym-555160"></a>

## FOnlineExternalUINull::ShowSendMessageUI

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineExternalUINull.h, строка 43 · prototype

```
bool FOnlineExternalUINull::ShowSendMessageUI(int32 LocalUserNum,const FShowSendMessageParams & ShowParams,const FOnShowSendMessageUIClosedDelegate & Delegate=FOnShowSendMessageUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0556.md#sym-555145)

<a id="sym-555161"></a>

## FOnlineExternalUINull::OnIdentityLoginComplete

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineExternalUINull.h, строка 50 · prototype

```
void FOnlineExternalUINull::OnIdentityLoginComplete(int32 LocalUserNum,bool bWasSuccessful,const FUniqueNetId & UserId,const FString & Error,FOnLoginUIClosedDelegate Delegate)
```

[Разбор связанной реализации](symbols-0556.md#sym-555134)

<a id="sym-555162"></a>

## FUserOnlineAccountNull::GetAuthAttribute

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.cpp, строка 14 · function

```
bool FUserOnlineAccountNull::GetAuthAttribute(const FString & AttrName,FString & OutAttrValue) const
```

AST · строки 14–23

```
16 Объявляет — const FString* FoundAttr = AdditionalAuthData.Find(AttrName);
17 Если (FoundAttr != NULL)
19   Записывает в OutAttrValue значение *FoundAttr
20   Возвращает true
22 Возвращает false
```

<a id="sym-555163"></a>

## FUserOnlineAccountNull::GetUserAttribute

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.cpp, строка 25 · function

```
bool FUserOnlineAccountNull::GetUserAttribute(const FString & AttrName,FString & OutAttrValue) const
```

AST · строки 25–34

```
27 Объявляет — const FString* FoundAttr = UserAttributes.Find(AttrName);
28 Если (FoundAttr != NULL)
30   Записывает в OutAttrValue значение *FoundAttr
31   Возвращает true
33 Возвращает false
```

<a id="sym-555164"></a>

## FUserOnlineAccountNull::SetUserAttribute

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.cpp, строка 36 · function

```
bool FUserOnlineAccountNull::SetUserAttribute(const FString & AttrName,const FString & AttrValue)
```

AST · строки 36–45

```
38 Объявляет — const FString* FoundAttr = UserAttributes.Find(AttrName);
39 Если (FoundAttr == NULL || *FoundAttr != AttrValue)
41   Вызывает UserAttributes.Add(AttrName, AttrValue)
42   Возвращает true
44 Возвращает false
```

<a id="sym-555165"></a>

## FOnlineIdentityNull::GenerateRandomUserId

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.cpp, строка 47 · function

```
FString FOnlineIdentityNull::GenerateRandomUserId(int32 LocalUserNum)
```

AST · строки 47–80

```
49 Объявляет — FString HostName;
50 Если (!ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetHostName(HostName))
53   Объявляет — bool bCanBindAll;
54   Объявляет — TSharedPtr<class FInternetAddr> Addr = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetLocalHostAddr(*GLog, bCanBindAll);
55   Записывает в HostName значение Addr->ToString(false)
58 Объявляет — bool bUseStableNullId = FOnlineSubsystemNull::bForceStableNullId;
59 Объявляет — FString UserSuffix;
61 Если (FOnlineSubsystemNull::bAddUserNumToNullId)
63   Записывает в UserSuffix значение FString::Printf(TEXT("-%d"), LocalUserNum)
66 Если (FPlatformProcess::IsFirstInstance() && !GIsEditor)
69   Записывает в bUseStableNullId значение true
72 Если (bUseStableNullId)
75   Возвращает FString::Printf(TEXT( "%s-%s%s" ), *HostName, *FPlatformMisc::GetLoginId().ToUpper(), *UserSuffix)
79 Возвращает FString::Printf(TEXT( "%s-%s%s" ), *HostName, *FGuid::NewGuid().ToString(), *UserSuffix)
```

<a id="sym-555166"></a>

## FOnlineIdentityNull::Login

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.cpp, строка 82 · function

```
bool FOnlineIdentityNull::Login(int32 LocalUserNum,const FOnlineAccountCredentials & AccountCredentials)
```

AST · строки 82–89

```
84 Возвращает LoginInternal(LocalUserNum, AccountCredentials, FOnLoginCompleteDelegate::CreateLambda( [this](int32 LocalUserNum, bool bWasSuccessful, const FUniqueNetId& UserId, const FString& ErrorStr) { TriggerOnLoginCompleteDelegates(LocalUserNum, bWasSuccessful, UserId, ErrorStr); }))
```

<a id="sym-555167"></a>

## FOnlineIdentityNull::Login::__anonaf48038d0102

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.cpp, строка 86 · function

```
FOnlineIdentityNull::Login::__anonaf48038d0102(int32 LocalUserNum, bool bWasSuccessful, const FUniqueNetId& UserId, const FString& ErrorStr)
```

Лямбда AST · строки 86–88

```
85 Захват лямбды — [this]
87 Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, bWasSuccessful, UserId, ErrorStr)
```

<a id="sym-555168"></a>

## FOnlineIdentityNull::LoginInternal

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.cpp, строка 91 · function

```
bool FOnlineIdentityNull::LoginInternal(int32 LocalUserNum,const FOnlineAccountCredentials & AccountCredentials,const FOnLoginCompleteDelegate & InCompletionDelegate)
```

AST · строки 91–148

```
93 Объявляет — FString ErrorStr;
94 Объявляет — TSharedPtr<FUserOnlineAccountNull> UserAccountPtr;
97 Если (LocalUserNum < 0 || LocalUserNum >= MAX_LOCAL_PLAYERS)
99   Записывает в ErrorStr значение FString::Printf(TEXT("Invalid LocalUserNum=%d"), LocalUserNum)
101 Иначе
101   Если (FOnlineSubsystemNull::bRequireShowLoginUI && !AccountCredentials.Type.Contains(TEXT("LoginUI")))
103     Записывает в ErrorStr значение TEXT("Only supports login using ShowLoginUI")
105   Иначе
105     Если (FOnlineSubsystemNull::bRequireLoginCredentials && AccountCredentials.Id.IsEmpty())
107       Записывает в ErrorStr значение TEXT("Invalid account id, string empty")
109     Иначе
111       Объявляет — FUniqueNetIdPtr* UserId = UserIds.Find(LocalUserNum);
112       Если (UserId == nullptr)
114         Объявляет — FString RandomUserId = GenerateRandomUserId(LocalUserNum);
116         Объявляет — const FUniqueNetIdRef NewUserId = FUniqueNetIdNull::Create(RandomUserId);
117         Записывает в UserAccountPtr значение MakeShareable(new FUserOnlineAccountNull(RandomUserId))
118         Вызывает UserAccountPtr->UserAttributes.Add(USER_ATTR_ID, RandomUserId)
121         Вызывает UserAccounts.Add(NewUserId, UserAccountPtr.ToSharedRef())
124         Вызывает UserIds.Add(LocalUserNum, UserAccountPtr->GetUserId())
126       Иначе
128         Записывает в UserAccountPtr значение UserAccounts.FindChecked(UserId->ToSharedRef())
132       Объявляет — FString LoginCountString = TEXT("0");
133       Вызывает UserAccountPtr->GetUserAttribute(USER_ATTR_NULL_LOGINCOUNT, LoginCountString)
134       Объявляет — int32 LoginCount = FCString::Atoi(*LoginCountString) + 1;
135       Записывает в LoginCountString значение FString::Printf(TEXT("%d"), LoginCount)
136       Вызывает UserAccountPtr->SetUserAttribute(USER_ATTR_NULL_LOGINCOUNT, LoginCountString)
139 Если (!ErrorStr.IsEmpty())
141   Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("Login request failed. %s"), *ErrorStr)
142   Вызывает InCompletionDelegate.Execute(LocalUserNum, false, *FUniqueNetIdNull::EmptyId(), ErrorStr)
143   Возвращает false
146 Вызывает InCompletionDelegate.Execute(LocalUserNum, true, *UserAccountPtr->GetUserId(), ErrorStr)
147 Возвращает true
```

<a id="sym-555169"></a>

## FOnlineIdentityNull::Logout

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.cpp, строка 150 · function

```
bool FOnlineIdentityNull::Logout(int32 LocalUserNum)
```

AST · строки 150–171

```
152 Объявляет — FUniqueNetIdPtr UserId = GetUniquePlayerId(LocalUserNum);
153 Если (UserId.IsValid())
156   Вызывает UserAccounts.Remove(UserId.ToSharedRef())
158   Вызывает UserIds.Remove(LocalUserNum)
160   Вызывает TriggerOnLogoutCompleteDelegates(LocalUserNum, true)
162   Возвращает true
164 Иначе
166   Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("No logged in user found for LocalUserNum=%d."), LocalUserNum)
168   Вызывает TriggerOnLogoutCompleteDelegates(LocalUserNum, false)
170 Возвращает false
```

<a id="sym-555170"></a>

## FOnlineIdentityNull::AutoLogin

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.cpp, строка 173 · function

```
bool FOnlineIdentityNull::AutoLogin(int32 LocalUserNum)
```

AST · строки 173–214

```
175 Объявляет — FString LoginStr;
176 Объявляет — FString PasswordStr;
177 Объявляет — FString TypeStr;
179 Вызывает FParse::Value(FCommandLine::Get(), TEXT("AUTH_LOGIN="), LoginStr)
180 Вызывает FParse::Value(FCommandLine::Get(), TEXT("AUTH_PASSWORD="), PasswordStr)
181 Вызывает FParse::Value(FCommandLine::Get(), TEXT("AUTH_TYPE="), TypeStr)
183 Объявляет — bool bEnableWarning = LoginStr.Len() > 0 || PasswordStr.Len() > 0 || TypeStr.Len() > 0;
185 Если (!LoginStr.IsEmpty())
187   Если (!PasswordStr.IsEmpty())
189     Если (!TypeStr.IsEmpty())
191       Возвращает Login(LocalUserNum, FOnlineAccountCredentials(TypeStr, LoginStr, PasswordStr))
193     Иначе
193       Если (bEnableWarning)
195         Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("AutoLogin missing AUTH_TYPE=<type>."))
198   Иначе
198     Если (bEnableWarning)
200       Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("AutoLogin missing AUTH_PASSWORD=<password>."))
203 Иначе
203   Если (!FOnlineSubsystemNull::bRequireLoginCredentials)
206     Возвращает Login(LocalUserNum, FOnlineAccountCredentials())
208   Иначе
208     Если (bEnableWarning)
210       Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("AutoLogin missing AUTH_LOGIN=<login id>."))
213 Возвращает false
```

<a id="sym-555171"></a>

## FOnlineIdentityNull::GetUserAccount

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.cpp, строка 216 · function

```
TSharedPtr<FUserOnlineAccount> FOnlineIdentityNull::GetUserAccount(const FUniqueNetId & UserId) const
```

AST · строки 216–226

```
218 Объявляет — TSharedPtr<FUserOnlineAccount> Result;
220 Если (const TSharedRef<FUserOnlineAccountNull>* FoundUserAccount = UserAccounts.Find(UserId.AsShared()))
222   Записывает в Result значение *FoundUserAccount
225 Возвращает Result
```

<a id="sym-555172"></a>

## FOnlineIdentityNull::GetAllUserAccounts

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.cpp, строка 228 · function

```
TArray<TSharedPtr<FUserOnlineAccount>> FOnlineIdentityNull::GetAllUserAccounts() const
```

AST · строки 228–238

```
230 Объявляет — TArray<TSharedPtr<FUserOnlineAccount> > Result;
232 Цикл — for (TUniqueNetIdMap<TSharedRef<FUserOnlineAccountNull>>::TConstIterator It(UserAccounts); It; ++It)
234   Вызывает Result.Add(It.Value())
237 Возвращает Result
```

<a id="sym-555173"></a>

## FOnlineIdentityNull::GetUniquePlayerId

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.cpp, строка 240 · function

```
FUniqueNetIdPtr FOnlineIdentityNull::GetUniquePlayerId(int32 LocalUserNum) const
```

AST · строки 240–248

```
242 Объявляет — const FUniqueNetIdPtr* FoundId = UserIds.Find(LocalUserNum);
243 Если (FoundId != NULL)
245   Возвращает *FoundId
247 Возвращает NULL
```

<a id="sym-555174"></a>

## FOnlineIdentityNull::CreateUniquePlayerId

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.cpp, строка 250 · function

```
FUniqueNetIdPtr FOnlineIdentityNull::CreateUniquePlayerId(uint8 * Bytes,int32 Size)
```

AST · строки 250–258

```
252 Если (Bytes != NULL && Size > 0)
254   Объявляет — FString StrId = FString::ConstructFromPtrSize((TCHAR*)Bytes, Size);
255   Возвращает FUniqueNetIdNull::Create(StrId)
257 Возвращает NULL
```

<a id="sym-555175"></a>

## FOnlineIdentityNull::CreateUniquePlayerId

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.cpp, строка 260 · function

```
FUniqueNetIdPtr FOnlineIdentityNull::CreateUniquePlayerId(const FString & Str)
```

Возвращает результат FUniqueNetIdNull::Create с аргументами Str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–263

```
262 Возвращает FUniqueNetIdNull::Create(Str)
```

<a id="sym-555176"></a>

## FOnlineIdentityNull::GetLoginStatus

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.cpp, строка 265 · function

```
ELoginStatus::Type FOnlineIdentityNull::GetLoginStatus(int32 LocalUserNum) const
```

AST · строки 265–273

```
267 Объявляет — FUniqueNetIdPtr UserId = GetUniquePlayerId(LocalUserNum);
268 Если (UserId.IsValid())
270   Возвращает GetLoginStatus(*UserId)
272 Возвращает ELoginStatus::NotLoggedIn
```

<a id="sym-555177"></a>

## FOnlineIdentityNull::GetLoginStatus

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.cpp, строка 275 · function

```
ELoginStatus::Type FOnlineIdentityNull::GetLoginStatus(const FUniqueNetId & UserId) const
```

AST · строки 275–298

```
277 Объявляет — TSharedPtr<FUserOnlineAccount> UserAccount = GetUserAccount(UserId);
278 Если (UserAccount.IsValid() && UserAccount->GetUserId()->IsValid())
281   Если (FOnlineSubsystemNull::bForceOfflineMode)
283     Возвращает ELoginStatus::UsingLocalProfile
285   Иначе
285     Если (FOnlineSubsystemNull::bOnlineRequiresSecondLogin)
287       Объявляет — FString LoginCountString = TEXT("0");
288       Вызывает UserAccount->GetUserAttribute(USER_ATTR_NULL_LOGINCOUNT, LoginCountString)
289       Объявляет — int32 LoginCount = FCString::Atoi(*LoginCountString);
290       Если (LoginCount < 2)
292         Возвращает ELoginStatus::UsingLocalProfile
295   Возвращает ELoginStatus::LoggedIn
297 Возвращает ELoginStatus::NotLoggedIn
```

<a id="sym-555178"></a>

## FOnlineIdentityNull::GetPlayerNickname

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.cpp, строка 300 · function

```
FString FOnlineIdentityNull::GetPlayerNickname(int32 LocalUserNum) const
```

AST · строки 300–309

```
302 Объявляет — FUniqueNetIdPtr UniqueId = GetUniquePlayerId(LocalUserNum);
303 Если (UniqueId.IsValid())
305   Возвращает UniqueId->ToString()
308 Возвращает TEXT("NullUser")
```

<a id="sym-555179"></a>

## FOnlineIdentityNull::GetPlayerNickname

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.cpp, строка 311 · function

```
FString FOnlineIdentityNull::GetPlayerNickname(const FUniqueNetId & UserId) const
```

Возвращает результат UserId.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–314

```
313 Возвращает UserId.ToString()
```

<a id="sym-555180"></a>

## FOnlineIdentityNull::GetAuthToken

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.cpp, строка 316 · function

```
FString FOnlineIdentityNull::GetAuthToken(int32 LocalUserNum) const
```

AST · строки 316–328

```
318 Объявляет — FUniqueNetIdPtr UserId = GetUniquePlayerId(LocalUserNum);
319 Если (UserId.IsValid())
321   Объявляет — TSharedPtr<FUserOnlineAccount> UserAccount = GetUserAccount(*UserId);
322   Если (UserAccount.IsValid())
324     Возвращает UserAccount->GetAccessToken()
327 Возвращает FString()
```

<a id="sym-555181"></a>

## FOnlineIdentityNull::RevokeAuthToken

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.cpp, строка 330 · function

```
void FOnlineIdentityNull::RevokeAuthToken(const FUniqueNetId & UserId,const FOnRevokeAuthTokenCompleteDelegate & Delegate)
```

AST · строки 330–338

```
332 Вызывает UE_LOG_ONLINE_IDENTITY(Display, TEXT("FOnlineIdentityNull::RevokeAuthToken not implemented"))
333 Объявляет — FUniqueNetIdRef UserIdRef(UserId.AsShared());
334 Вызывает NullSubsystem->ExecuteNextTick([UserIdRef, Delegate]() { Delegate.ExecuteIfBound(*UserIdRef, FOnlineError(FString(TEXT("RevokeAuthToken not implemented")))); })
```

<a id="sym-555182"></a>

## FOnlineIdentityNull::RevokeAuthToken::__anonaf48038d0202

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.cpp, строка 335 · function

```
FOnlineIdentityNull::RevokeAuthToken::__anonaf48038d0202()
```

Лямбда AST · строки 335–337

```
334 Захват лямбды — [UserIdRef, Delegate]
336 Вызывает Delegate.ExecuteIfBound(*UserIdRef, FOnlineError(FString(TEXT("RevokeAuthToken not implemented"))))
```

<a id="sym-555183"></a>

## FOnlineIdentityNull::FOnlineIdentityNull

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.cpp, строка 340 · function

```
FOnlineIdentityNull::FOnlineIdentityNull(FOnlineSubsystemNull * InSubsystem)
```

AST · строки 340–348

```
341 Инициализирует — : NullSubsystem(InSubsystem)
343 Если (FOnlineSubsystemNull::bAutoLoginAtStartup)
346   Вызывает Login(0, FOnlineAccountCredentials(TEXT("DummyType"), TEXT("DummyUser"), TEXT("DummyId")) )
```

<a id="sym-555184"></a>

## FOnlineIdentityNull::~FOnlineIdentityNull

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.cpp, строка 350 · function

```
FOnlineIdentityNull::~FOnlineIdentityNull()
```

AST · строки 350–352

```
351 Пустое тело функции.
```

<a id="sym-555185"></a>

## FOnlineIdentityNull::GetUserPrivilege

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.cpp, строка 354 · function

```
void FOnlineIdentityNull::GetUserPrivilege(const FUniqueNetId & UserId,EUserPrivileges::Type Privilege,const FOnGetUserPrivilegeCompleteDelegate & Delegate,EShowPrivilegeResolveUI ShowResolveUI)
```

AST · строки 354–361

```
356 Если (FOnlineSubsystemNull::bForceOfflineMode && Privilege == EUserPrivileges::CanPlayOnline)
358   Вызывает Delegate.ExecuteIfBound(UserId, Privilege, (uint32)EPrivilegeResults::NetworkConnectionUnavailable)
360 Вызывает Delegate.ExecuteIfBound(UserId, Privilege, (uint32)EPrivilegeResults::NoFailures)
```

<a id="sym-555186"></a>

## FOnlineIdentityNull::GetPlatformUserIdFromUniqueNetId

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.cpp, строка 363 · function

```
FPlatformUserId FOnlineIdentityNull::GetPlatformUserIdFromUniqueNetId(const FUniqueNetId & UniqueNetId) const
```

AST · строки 363–375

```
365 Цикл — for (int i = 0; i < MAX_LOCAL_PLAYERS; ++i)
367   Объявляет — auto CurrentUniqueId = GetUniquePlayerId(i);
368   Если (CurrentUniqueId.IsValid() && (*CurrentUniqueId == UniqueNetId))
370     Возвращает GetPlatformUserIdFromLocalUserNum(i)
374 Возвращает PLATFORMUSERID_NONE
```

<a id="sym-555187"></a>

## FOnlineIdentityNull::GetAuthType

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.cpp, строка 377 · function

```
FString FOnlineIdentityNull::GetAuthType() const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–380

```
379 Возвращает TEXT("")
```

<a id="sym-555188"></a>

## FUserOnlineAccountNull::GetUserId

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.h, строка 21 · function

```
FUniqueNetIdRef FUserOnlineAccountNull::GetUserId() const
```

AST · строки 21–21

```
21 Возвращает UserIdPtr
```

<a id="sym-555189"></a>

## FUserOnlineAccountNull::GetRealName

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.h, строка 22 · function

```
FString FUserOnlineAccountNull::GetRealName() const
```

Возвращает результат TEXT с аргументами "DummyRealName". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает TEXT("DummyRealName")
```

<a id="sym-555190"></a>

## FUserOnlineAccountNull::GetDisplayName

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.h, строка 23 · function

```
FString FUserOnlineAccountNull::GetDisplayName(const FString & Platform=FString ()) const
```

Возвращает результат TEXT с аргументами "DummyDisplayName". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает TEXT("DummyDisplayName")
```

<a id="sym-555191"></a>

## FUserOnlineAccountNull::GetUserAttribute

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.h, строка 24 · prototype

```
bool FUserOnlineAccountNull::GetUserAttribute(const FString & AttrName,FString & OutAttrValue) const
```

[Разбор связанной реализации](symbols-0556.md#sym-555163)

<a id="sym-555192"></a>

## FUserOnlineAccountNull::SetUserAttribute

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.h, строка 25 · prototype

```
bool FUserOnlineAccountNull::SetUserAttribute(const FString & AttrName,const FString & AttrValue)
```

[Разбор связанной реализации](symbols-0556.md#sym-555164)

<a id="sym-555193"></a>

## FUserOnlineAccountNull::GetAccessToken

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.h, строка 29 · function

```
FString FUserOnlineAccountNull::GetAccessToken() const
```

Возвращает результат TEXT с аргументами "DummyAuthTicket". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает TEXT("DummyAuthTicket")
```

<a id="sym-555194"></a>

## FUserOnlineAccountNull::GetAuthAttribute

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.h, строка 30 · prototype

```
bool FUserOnlineAccountNull::GetAuthAttribute(const FString & AttrName,FString & OutAttrValue) const
```

[Разбор связанной реализации](symbols-0556.md#sym-555162)

<a id="sym-555195"></a>

## FUserOnlineAccountNull::FUserOnlineAccountNull

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.h, строка 34 · function

```
FUserOnlineAccountNull::FUserOnlineAccountNull(const FString & InUserId=TEXT (""))
```

AST · строки 34–36

```
35 Инициализирует — : UserIdPtr(FUniqueNetIdNull::Create(InUserId))
36 Пустое тело функции.
```

<a id="sym-555196"></a>

## FUserOnlineAccountNull::~FUserOnlineAccountNull

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.h, строка 38 · prototype

```
FUserOnlineAccountNull::~FUserOnlineAccountNull()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-555197"></a>

## FOnlineIdentityNull::Login

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.h, строка 58 · prototype

```
bool FOnlineIdentityNull::Login(int32 LocalUserNum,const FOnlineAccountCredentials & AccountCredentials)
```

[Разбор связанной реализации](symbols-0556.md#sym-555166)

<a id="sym-555198"></a>

## FOnlineIdentityNull::Logout

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.h, строка 59 · prototype

```
bool FOnlineIdentityNull::Logout(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0556.md#sym-555169)

<a id="sym-555199"></a>

## FOnlineIdentityNull::AutoLogin

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.h, строка 60 · prototype

```
bool FOnlineIdentityNull::AutoLogin(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0556.md#sym-555170)

<a id="sym-555200"></a>

## FOnlineIdentityNull::GetUserAccount

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.h, строка 61 · prototype

```
TSharedPtr<FUserOnlineAccount> FOnlineIdentityNull::GetUserAccount(const FUniqueNetId & UserId) const
```

[Разбор связанной реализации](symbols-0556.md#sym-555171)

<a id="sym-555201"></a>

## FOnlineIdentityNull::GetAllUserAccounts

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.h, строка 62 · prototype

```
TArray<TSharedPtr<FUserOnlineAccount>> FOnlineIdentityNull::GetAllUserAccounts() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555172)

<a id="sym-555202"></a>

## FOnlineIdentityNull::GetUniquePlayerId

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.h, строка 63 · prototype

```
FUniqueNetIdPtr FOnlineIdentityNull::GetUniquePlayerId(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0556.md#sym-555173)

<a id="sym-555203"></a>

## FOnlineIdentityNull::CreateUniquePlayerId

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.h, строка 64 · prototype

```
FUniqueNetIdPtr FOnlineIdentityNull::CreateUniquePlayerId(uint8 * Bytes,int32 Size)
```

[Разбор связанной реализации](symbols-0556.md#sym-555174)

<a id="sym-555204"></a>

## FOnlineIdentityNull::CreateUniquePlayerId

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.h, строка 65 · prototype

```
FUniqueNetIdPtr FOnlineIdentityNull::CreateUniquePlayerId(const FString & Str)
```

[Разбор связанной реализации](symbols-0556.md#sym-555175)

<a id="sym-555205"></a>

## FOnlineIdentityNull::GetLoginStatus

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.h, строка 66 · prototype

```
ELoginStatus::Type FOnlineIdentityNull::GetLoginStatus(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0556.md#sym-555176)

<a id="sym-555206"></a>

## FOnlineIdentityNull::GetLoginStatus

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.h, строка 67 · prototype

```
ELoginStatus::Type FOnlineIdentityNull::GetLoginStatus(const FUniqueNetId & UserId) const
```

[Разбор связанной реализации](symbols-0556.md#sym-555177)

<a id="sym-555207"></a>

## FOnlineIdentityNull::GetPlayerNickname

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.h, строка 68 · prototype

```
FString FOnlineIdentityNull::GetPlayerNickname(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0556.md#sym-555178)

<a id="sym-555208"></a>

## FOnlineIdentityNull::GetPlayerNickname

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.h, строка 69 · prototype

```
FString FOnlineIdentityNull::GetPlayerNickname(const FUniqueNetId & UserId) const
```

[Разбор связанной реализации](symbols-0556.md#sym-555179)

<a id="sym-555209"></a>

## FOnlineIdentityNull::GetAuthToken

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.h, строка 70 · prototype

```
FString FOnlineIdentityNull::GetAuthToken(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0556.md#sym-555180)

<a id="sym-555210"></a>

## FOnlineIdentityNull::RevokeAuthToken

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.h, строка 71 · prototype

```
void FOnlineIdentityNull::RevokeAuthToken(const FUniqueNetId & UserId,const FOnRevokeAuthTokenCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0556.md#sym-555181)

<a id="sym-555211"></a>

## FOnlineIdentityNull::GetUserPrivilege

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.h, строка 72 · prototype

```
void FOnlineIdentityNull::GetUserPrivilege(const FUniqueNetId & UserId,EUserPrivileges::Type Privilege,const FOnGetUserPrivilegeCompleteDelegate & Delegate,EShowPrivilegeResolveUI ShowResolveUI=EShowPrivilegeResolveUI::Default)
```

[Разбор связанной реализации](symbols-0556.md#sym-555185)

<a id="sym-555212"></a>

## FOnlineIdentityNull::GetPlatformUserIdFromUniqueNetId

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.h, строка 73 · prototype

```
FPlatformUserId FOnlineIdentityNull::GetPlatformUserIdFromUniqueNetId(const FUniqueNetId & UniqueNetId) const
```

[Разбор связанной реализации](symbols-0556.md#sym-555186)

<a id="sym-555213"></a>

## FOnlineIdentityNull::GetAuthType

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.h, строка 74 · prototype

```
FString FOnlineIdentityNull::GetAuthType() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555187)

<a id="sym-555214"></a>

## FOnlineIdentityNull::FOnlineIdentityNull

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.h, строка 83 · prototype

```
FOnlineIdentityNull::FOnlineIdentityNull(FOnlineSubsystemNull * InSubsystem)
```

[Разбор связанной реализации](symbols-0556.md#sym-555183)

Комментарий исходника

```
Constructor

@param InSubsystem online subsystem being used
```

<a id="sym-555215"></a>

## FOnlineIdentityNull::~FOnlineIdentityNull

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.h, строка 88 · prototype

```
FOnlineIdentityNull::~FOnlineIdentityNull()
```

[Разбор связанной реализации](symbols-0556.md#sym-555184)

Комментарий исходника

```
Destructor
```

<a id="sym-555216"></a>

## FOnlineIdentityNull::LoginInternal

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.h, строка 91 · prototype

```
bool FOnlineIdentityNull::LoginInternal(int32 LocalUserNum,const FOnlineAccountCredentials & AccountCredentials,const FOnLoginCompleteDelegate & InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0556.md#sym-555168)

Комментарий исходника

```
Login and call arbitrary callback instead of registered one
```

<a id="sym-555217"></a>

## FOnlineIdentityNull::GenerateRandomUserId

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.h, строка 94 · prototype

```
FString FOnlineIdentityNull::GenerateRandomUserId(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0556.md#sym-555165)

Комментарий исходника

```
Creates a unique id for a user, may be stable based on config/command line
```

<a id="sym-555218"></a>

## FOnlineIdentityNull::FOnlineIdentityNull

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineIdentityNull.h, строка 101 · prototype

```
FOnlineIdentityNull::FOnlineIdentityNull()
```

Явное объявление · строки 101–101

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-555219"></a>

## FOnlineLeaderboardsNull::ReadLeaderboards

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineLeaderboardInterfaceNull.cpp, строка 7 · function

```
bool FOnlineLeaderboardsNull::ReadLeaderboards(const TArray<FUniqueNetIdRef> & Players,FOnlineLeaderboardReadRef & ReadObject)
```

AST · строки 7–50

```
10 Записывает в ReadObject->ReadState значение EOnlineAsyncTaskState::Failed
11 Вызывает ReadObject->Rows.Empty()
13 Объявляет — const int32 NumPlayerIds = Players.Num();
14 Если (NumPlayerIds)
16   Записывает в ReadObject->ReadState значение EOnlineAsyncTaskState::Done
18   Объявляет — FLeaderboardNull* Leaderboard = Leaderboards.Find(ReadObject->LeaderboardName);
19   Если (Leaderboard)
21     Цикл — for (int32 RowIdx=0; RowIdx<Leaderboard->Rows.Num(); ++RowIdx)
23       Объявляет — FUniqueNetIdPtr RowPlayerID = Leaderboard->Rows[RowIdx].PlayerId;
24       Цикл — for (int32 PlayerIdIdx = 0; PlayerIdIdx < NumPlayerIds; ++PlayerIdIdx)
26         Объявляет — FUniqueNetIdPtr PlayerID = Players[PlayerIdIdx];
27         Если (PlayerID.IsValid() && RowPlayerID.IsValid() && (*PlayerID.Get() == *RowPlayerID.Get()))
29           Вызывает ReadObject->Rows.Add(Leaderboard->Rows[RowIdx])
36   Цикл — for (int32 PlayerIdIdx=0; PlayerIdIdx < NumPlayerIds; ++PlayerIdIdx)
38     Если (ReadObject->FindPlayerRecord(*Players[PlayerIdIdx]) == NULL)
41       Объявляет — FOnlineStatsRow NewRow(Players[PlayerIdIdx]->ToString(), Players[PlayerIdIdx]);
42       Записывает в NewRow.Rank значение -1
43       Вызывает ReadObject->Rows.Add(NewRow)
48 Вызывает TriggerOnLeaderboardReadCompleteDelegates((ReadObject->ReadState == EOnlineAsyncTaskState::Done) ? true : false)
49 Возвращает true
```

<a id="sym-555220"></a>

## FOnlineLeaderboardsNull::ReadLeaderboardsForFriends

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineLeaderboardInterfaceNull.cpp, строка 52 · function

```
bool FOnlineLeaderboardsNull::ReadLeaderboardsForFriends(int32 LocalUserNum,FOnlineLeaderboardReadRef & ReadObject)
```

AST · строки 52–81

```
54 Объявляет — TArray< FUniqueNetIdRef > FriendsList;
57 Вызывает check(NullSubsystem)
58 Объявляет — IOnlineIdentityPtr Identity = NullSubsystem->GetIdentityInterface();
59 Если (Identity.IsValid())
61   Если (Identity->GetUniquePlayerId(LocalUserNum).IsValid())
63     Вызывает FriendsList.Add(Identity->GetUniquePlayerId(LocalUserNum).ToSharedRef())
68 Объявляет — FLeaderboardNull* Leaderboard = Leaderboards.Find(ReadObject->LeaderboardName);
69 Если (Leaderboard)
71   Цикл — for (int32 UserIdx = 0; UserIdx < Leaderboard->Rows.Num(); ++UserIdx)
73     Если (Leaderboard->Rows[UserIdx].PlayerId.IsValid())
75       Вызывает FriendsList.AddUnique(Leaderboard->Rows[UserIdx].PlayerId.ToSharedRef())
80 Возвращает ReadLeaderboards(FriendsList, ReadObject)
```

<a id="sym-555221"></a>

## FOnlineLeaderboardsNull::ReadLeaderboardsAroundRank

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineLeaderboardInterfaceNull.cpp, строка 83 · function

```
bool FOnlineLeaderboardsNull::ReadLeaderboardsAroundRank(int32 Rank,uint32 Range,FOnlineLeaderboardReadRef & ReadObject)
```

AST · строки 83–87

```
85 Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("FOnlineLeaderboardsNull::ReadLeaderboardsAroundRank is currently not supported."))
86 Возвращает false
```

<a id="sym-555222"></a>

## FOnlineLeaderboardsNull::ReadLeaderboardsAroundUser

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineLeaderboardInterfaceNull.cpp, строка 88 · function

```
bool FOnlineLeaderboardsNull::ReadLeaderboardsAroundUser(FUniqueNetIdRef Player,uint32 Range,FOnlineLeaderboardReadRef & ReadObject)
```

AST · строки 88–92

```
90 Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("FOnlineLeaderboardsNull::ReadLeaderboardsAroundUser is currently not supported."))
91 Возвращает false
```

<a id="sym-555223"></a>

## FOnlineLeaderboardsNull::FreeStats

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineLeaderboardInterfaceNull.cpp, строка 94 · function

```
void FOnlineLeaderboardsNull::FreeStats(FOnlineLeaderboardRead & ReadObject)
```

AST · строки 94–97

```
95 Пустое тело функции.
```

<a id="sym-555224"></a>

## FOnlineLeaderboardsNull::WriteLeaderboards

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineLeaderboardInterfaceNull.cpp, строка 99 · function

```
bool FOnlineLeaderboardsNull::WriteLeaderboards(const FName & SessionName,const FUniqueNetId & Player,FOnlineLeaderboardWrite & WriteObject)
```

AST · строки 99–157

```
101 Объявляет — bool bWasSuccessful = true;
103 Объявляет — int32 NumLeaderboards = WriteObject.LeaderboardNames.Num();
104 Цикл — for (int32 LeaderboardIdx = 0; LeaderboardIdx < NumLeaderboards; ++LeaderboardIdx)
107   Объявляет — FLeaderboardNull* Leaderboard = FindOrCreateLeaderboard(WriteObject.LeaderboardNames[LeaderboardIdx], WriteObject.SortMethod, WriteObject.DisplayFormat);
108   Вызывает check(Leaderboard)
110   Объявляет — FOnlineStatsRow* PlayerRow = Leaderboard->FindOrCreatePlayerRecord(Player);
111   Вызывает check(PlayerRow)
113   Цикл — for (FStatPropertyArray::TConstIterator It(WriteObject.Properties); It; ++It)
115     Объявляет — const FString& StatName = It.Key();
116     Объявляет — const FVariantData& Stat = It.Value();
117     Объявляет — FVariantData* ExistingStat = PlayerRow->Columns.Find(StatName);
118     Если (ExistingStat)
121       Объявляет — bool bJustAssign = true;
123       Если ((ExistingStat->GetType() == Stat.GetType()) && (Stat.GetType() == EOnlineKeyValuePairDataType::Int32))
125         Объявляет — int32 NewValue;
126         Объявляет — int32 OldValue;
127         Вызывает Stat.GetValue(NewValue)
128         Вызывает ExistingStat->GetValue(OldValue)
130         Выбор ветви — switch (WriteObject.SortMethod)
132           Ветка ELeaderboardSort::Ascending
133             Записывает в bJustAssign значение NewValue < OldValue
134             Выходит из ближайшего цикла или switch — break;
135           Ветка ELeaderboardSort::Descending
136             Записывает в bJustAssign значение NewValue > OldValue
137             Выходит из ближайшего цикла или switch — break;
138           Ветка default
139             Записывает в bJustAssign значение true
143       Если (bJustAssign)
145         Записывает в *ExistingStat значение Stat
148     Иначе
150       Вызывает PlayerRow->Columns.Add(StatName, Stat)
156 Возвращает bWasSuccessful
```

<a id="sym-555225"></a>

## FOnlineLeaderboardsNull::FindOrCreateLeaderboard

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineLeaderboardInterfaceNull.cpp, строка 159 · function

```
FOnlineLeaderboardsNull::FLeaderboardNull * FOnlineLeaderboardsNull::FindOrCreateLeaderboard(const FString & LeaderboardName,ELeaderboardSort::Type SortMethod,ELeaderboardFormat::Type DisplayFormat)
```

AST · строки 159–171

```
161 Объявляет — FLeaderboardNull* Existing = Leaderboards.Find(LeaderboardName);
162 Если (Existing == NULL)
164   Объявляет — FLeaderboardNull NewLeaderboard;
165   Записывает в NewLeaderboard.LeaderboardName значение LeaderboardName
166   Вызывает Leaderboards.Add(LeaderboardName, NewLeaderboard)
169 Вызывает check(Leaderboards.Find(LeaderboardName))
170 Возвращает Leaderboards.Find(LeaderboardName)
```

<a id="sym-555226"></a>

## FOnlineLeaderboardsNull::FlushLeaderboards

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineLeaderboardInterfaceNull.cpp, строка 173 · function

```
bool FOnlineLeaderboardsNull::FlushLeaderboards(const FName & SessionName)
```

AST · строки 173–177

```
175 Вызывает TriggerOnLeaderboardFlushCompleteDelegates(SessionName, true)
176 Возвращает true
```

<a id="sym-555227"></a>

## FOnlineLeaderboardsNull::WriteOnlinePlayerRatings

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineLeaderboardInterfaceNull.cpp, строка 179 · function

```
bool FOnlineLeaderboardsNull::WriteOnlinePlayerRatings(const FName & SessionName,int32 LeaderboardId,const TArray<FOnlinePlayerScore> & PlayerScores)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 179–183

```
182 Возвращает false
```

<a id="sym-555228"></a>

## FOnlineLeaderboardsNull::FLeaderboardNull::FindOrCreatePlayerRecord

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineLeaderboardInterfaceNull.h, строка 26 · function

```
FOnlineStatsRow * FOnlineLeaderboardsNull::FLeaderboardNull::FindOrCreatePlayerRecord(const FUniqueNetId & UserId)
```

AST · строки 26–39

```
28 Объявляет — FOnlineStatsRow* Row = FindPlayerRecord(UserId);
29 Если (Row == NULL)
32   Объявляет — FOnlineStatsRow NewRow(UserId.ToString(), FUniqueNetIdNull::Create(UserId));
33   Записывает в NewRow.Rank значение -1
34   Вызывает Rows.Add(NewRow)
37 Вызывает check(FindPlayerRecord(UserId))
38 Возвращает FindPlayerRecord(UserId)
```

<a id="sym-555229"></a>

## FOnlineLeaderboardsNull::FOnlineLeaderboardsNull

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineLeaderboardInterfaceNull.h, строка 48 · function

```
FOnlineLeaderboardsNull::FOnlineLeaderboardsNull()
```

AST · строки 48–51

```
48 Инициализирует — : NullSubsystem(NULL)
50 Пустое тело функции.
```

<a id="sym-555230"></a>

## FOnlineLeaderboardsNull::FindOrCreateLeaderboard

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineLeaderboardInterfaceNull.h, строка 61 · prototype

```
FLeaderboardNull * FOnlineLeaderboardsNull::FindOrCreateLeaderboard(const FString & LeaderboardName,ELeaderboardSort::Type SortMethod,ELeaderboardFormat::Type DisplayFormat)
```

[Разбор связанной реализации](symbols-0556.md#sym-555225)

Комментарий исходника

```
Creates a Null leaderboard

If the leaderboard already exists, the leaderboard data will still be retrieved
@param LeaderboardName name of leaderboard to create
@param SortMethod method the leaderboard scores will be sorted, ignored if leaderboard exists
@param DisplayFormat type of data the leaderboard represents, ignored if leaderboard exists
```

<a id="sym-555231"></a>

## FOnlineLeaderboardsNull::~FOnlineLeaderboardsNull

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineLeaderboardInterfaceNull.h, строка 72 · prototype

```
FOnlineLeaderboardsNull::~FOnlineLeaderboardsNull()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-555232"></a>

## FOnlineLeaderboardsNull::ReadLeaderboards

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineLeaderboardInterfaceNull.h, строка 75 · prototype

```
bool FOnlineLeaderboardsNull::ReadLeaderboards(const TArray<FUniqueNetIdRef> & Players,FOnlineLeaderboardReadRef & ReadObject)
```

[Разбор связанной реализации](symbols-0556.md#sym-555219)

Комментарий исходника

```
IOnlineLeaderboards
```

<a id="sym-555233"></a>

## FOnlineLeaderboardsNull::ReadLeaderboardsForFriends

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineLeaderboardInterfaceNull.h, строка 76 · prototype

```
bool FOnlineLeaderboardsNull::ReadLeaderboardsForFriends(int32 LocalUserNum,FOnlineLeaderboardReadRef & ReadObject)
```

[Разбор связанной реализации](symbols-0556.md#sym-555220)

<a id="sym-555234"></a>

## FOnlineLeaderboardsNull::ReadLeaderboardsAroundRank

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineLeaderboardInterfaceNull.h, строка 77 · prototype

```
bool FOnlineLeaderboardsNull::ReadLeaderboardsAroundRank(int32 Rank,uint32 Range,FOnlineLeaderboardReadRef & ReadObject)
```

[Разбор связанной реализации](symbols-0556.md#sym-555221)

<a id="sym-555235"></a>

## FOnlineLeaderboardsNull::ReadLeaderboardsAroundUser

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineLeaderboardInterfaceNull.h, строка 78 · prototype

```
bool FOnlineLeaderboardsNull::ReadLeaderboardsAroundUser(FUniqueNetIdRef Player,uint32 Range,FOnlineLeaderboardReadRef & ReadObject)
```

[Разбор связанной реализации](symbols-0556.md#sym-555222)

<a id="sym-555236"></a>

## FOnlineLeaderboardsNull::FreeStats

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineLeaderboardInterfaceNull.h, строка 79 · prototype

```
void FOnlineLeaderboardsNull::FreeStats(FOnlineLeaderboardRead & ReadObject)
```

[Разбор связанной реализации](symbols-0556.md#sym-555223)

<a id="sym-555237"></a>

## FOnlineLeaderboardsNull::WriteLeaderboards

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineLeaderboardInterfaceNull.h, строка 80 · prototype

```
bool FOnlineLeaderboardsNull::WriteLeaderboards(const FName & SessionName,const FUniqueNetId & Player,FOnlineLeaderboardWrite & WriteObject)
```

[Разбор связанной реализации](symbols-0556.md#sym-555224)

<a id="sym-555238"></a>

## FOnlineLeaderboardsNull::FlushLeaderboards

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineLeaderboardInterfaceNull.h, строка 81 · prototype

```
bool FOnlineLeaderboardsNull::FlushLeaderboards(const FName & SessionName)
```

[Разбор связанной реализации](symbols-0556.md#sym-555226)

<a id="sym-555239"></a>

## FOnlineLeaderboardsNull::WriteOnlinePlayerRatings

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineLeaderboardInterfaceNull.h, строка 82 · prototype

```
bool FOnlineLeaderboardsNull::WriteOnlinePlayerRatings(const FName & SessionName,int32 LeaderboardId,const TArray<FOnlinePlayerScore> & PlayerScores)
```

[Разбор связанной реализации](symbols-0556.md#sym-555227)

<a id="sym-555240"></a>

## FMessageSanitizerNull::FMessageSanitizerNull

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineMessageSanitizerNull.cpp, строка 6 · function

```
FMessageSanitizerNull::FMessageSanitizerNull()
```

AST · строки 6–9

```
7 Инициализирует — : RequestId(0)
8 Пустое тело функции.
```

<a id="sym-555241"></a>

## FMessageSanitizerNull::~FMessageSanitizerNull

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineMessageSanitizerNull.cpp, строка 11 · function

```
FMessageSanitizerNull::~FMessageSanitizerNull()
```

AST · строки 11–17

```
13 Перебор — for (TPair<int32, FTSTicker::FDelegateHandle>& Pair : RequestIdHandleMap)
15   Вызывает FTSTicker::RemoveTicker(Pair.Value)
```

<a id="sym-555242"></a>

## FMessageSanitizerNull::SanitizeDisplayName

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineMessageSanitizerNull.cpp, строка 19 · function

```
void FMessageSanitizerNull::SanitizeDisplayName(const FString & DisplayName,const FOnMessageProcessed & CompletionDelegate)
```

AST · строки 19–36

```
21 Объявляет — float Delay = 3.0f;
22 Объявляет — int32 ThisRequest = RequestId++;
24 Объявляет — FTSTicker::FDelegateHandle TickerHandle = FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this, DisplayName, CompletionDelegate, ThisRequest](float) -> bool { QUICK_SCOPE_CYCLE_COUNTER(STAT_FMessageSanitizerNull_SanitizeDisplayName); FString CleanString; PerformSanitize(DisplayName, CleanString); CompletionDelegate.ExecuteIfBound(true, CleanString); UE_LOG_ONLINE(Verbose, TEXT("Completed MCP Test sanitize of string %s (result: %s)"), *DisplayName, *CleanString); RequestIdHandleMap.Remove(ThisRequest); return false; }), Delay);
35 Вызывает RequestIdHandleMap.Add(ThisRequest, TickerHandle)
```

<a id="sym-555243"></a>

## FMessageSanitizerNull::SanitizeDisplayName::__anon13a8d5410102

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineMessageSanitizerNull.cpp, строка 25 · function

```
bool FMessageSanitizerNull::SanitizeDisplayName::__anon13a8d5410102(float)
```

Лямбда AST · строки 25–33

```
24 Захват лямбды — [this, DisplayName, CompletionDelegate, ThisRequest]
26 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FMessageSanitizerNull_SanitizeDisplayName)
27 Объявляет — FString CleanString;
28 Вызывает PerformSanitize(DisplayName, CleanString)
29 Вызывает CompletionDelegate.ExecuteIfBound(true, CleanString)
30 Вызывает UE_LOG_ONLINE(Verbose, TEXT("Completed MCP Test sanitize of string %s (result: %s)"), *DisplayName, *CleanString)
31 Вызывает RequestIdHandleMap.Remove(ThisRequest)
32 Возвращает false
```

<a id="sym-555244"></a>

## FMessageSanitizerNull::SanitizeDisplayNames

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineMessageSanitizerNull.cpp, строка 38 · function

```
void FMessageSanitizerNull::SanitizeDisplayNames(const TArray<FString> & DisplayNames,const FOnMessageArrayProcessed & CompletionDelegate)
```

AST · строки 38–60

```
40 Объявляет — float Delay = 3.0f;
41 Объявляет — int32 ThisRequest = RequestId++;
43 Объявляет — FTSTicker::FDelegateHandle TickerHandle = FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this, DisplayNames, CompletionDelegate, ThisRequest](float) -> bool { QUICK_SCOPE_CYCLE_COUNTER(STAT_FMessageSanitizerNull_SanitizeDisplayNames); TArray<FString> OutStrings; for (const FString& String : DisplayNames) { FString CleanString; PerformSanitize(String, CleanString); OutStrings.Add(MoveTemp(CleanString)); } CompletionDelegate.ExecuteIfBound(true, OutStrings); UE_LOG_ONLINE(Verbose, TEXT("Completed MCP Test sanitize of %d strings."), DisplayNames.Num()); RequestIdHandleMap.Remove(ThisRequest); return false; }), Delay);
59 Вызывает RequestIdHandleMap.Add(ThisRequest, TickerHandle)
```

<a id="sym-555245"></a>

## FMessageSanitizerNull::SanitizeDisplayNames::__anon13a8d5410202

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineMessageSanitizerNull.cpp, строка 44 · function

```
bool FMessageSanitizerNull::SanitizeDisplayNames::__anon13a8d5410202(float)
```

Лямбда AST · строки 44–57

```
43 Захват лямбды — [this, DisplayNames, CompletionDelegate, ThisRequest]
45 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FMessageSanitizerNull_SanitizeDisplayNames)
46 Объявляет — TArray<FString> OutStrings;
47 Перебор — for (const FString& String : DisplayNames)
49   Объявляет — FString CleanString;
50   Вызывает PerformSanitize(String, CleanString)
51   Вызывает OutStrings.Add(MoveTemp(CleanString))
53 Вызывает CompletionDelegate.ExecuteIfBound(true, OutStrings)
54 Вызывает UE_LOG_ONLINE(Verbose, TEXT("Completed MCP Test sanitize of %d strings."), DisplayNames.Num())
55 Вызывает RequestIdHandleMap.Remove(ThisRequest)
56 Возвращает false
```

<a id="sym-555246"></a>

## FMessageSanitizerNull::PerformSanitize

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineMessageSanitizerNull.cpp, строка 62 · function

```
void FMessageSanitizerNull::PerformSanitize(const FString & RawString,FString & OutCleanString) const
```

AST · строки 62–65

```
64 Записывает в OutCleanString значение RawString.Replace(TEXT("dirty"), TEXT("d***y"))
```

<a id="sym-555247"></a>

## FMessageSanitizerNull::QueryBlockedUser

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineMessageSanitizerNull.cpp, строка 67 · function

```
void FMessageSanitizerNull::QueryBlockedUser(int32 LocalUserNum,const FString & FromUserIdStr,const FString & FromPlatform,const FOnQueryUserBlockedResponse & CompletionDelegate)
```

AST · строки 67–73

```
69 Объявляет — FBlockedQueryResult Result;
70 Записывает в Result.UserId значение FromUserIdStr
71 Записывает в Result.bIsBlocked значение false
72 Вызывает CompletionDelegate.ExecuteIfBound(Result)
```

<a id="sym-555248"></a>

## FMessageSanitizerNull::ResetBlockedUserCache

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineMessageSanitizerNull.cpp, строка 75 · function

```
void FMessageSanitizerNull::ResetBlockedUserCache()
```

AST · строки 75–77

```
76 Пустое тело функции.
```

<a id="sym-555249"></a>

## FMessageSanitizerNull::SanitizeDisplayName

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineMessageSanitizerNull.h, строка 17 · prototype

```
void FMessageSanitizerNull::SanitizeDisplayName(const FString & DisplayName,const FOnMessageProcessed & CompletionDelegate)
```

[Разбор связанной реализации](symbols-0556.md#sym-555242)

Комментарий исходника

```
IMessageSanitizer
```

<a id="sym-555250"></a>

## FMessageSanitizerNull::SanitizeDisplayNames

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineMessageSanitizerNull.h, строка 18 · prototype

```
void FMessageSanitizerNull::SanitizeDisplayNames(const TArray<FString> & DisplayNames,const FOnMessageArrayProcessed & CompletionDelegate)
```

[Разбор связанной реализации](symbols-0556.md#sym-555244)

<a id="sym-555251"></a>

## FMessageSanitizerNull::QueryBlockedUser

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineMessageSanitizerNull.h, строка 19 · prototype

```
void FMessageSanitizerNull::QueryBlockedUser(int32 LocalUserNum,const FString & FromUserIdStr,const FString & FromPlatform,const FOnQueryUserBlockedResponse & InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0556.md#sym-555247)

<a id="sym-555252"></a>

## FMessageSanitizerNull::ResetBlockedUserCache

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineMessageSanitizerNull.h, строка 20 · prototype

```
void FMessageSanitizerNull::ResetBlockedUserCache()
```

[Разбор связанной реализации](symbols-0556.md#sym-555248)

<a id="sym-555253"></a>

## FMessageSanitizerNull::FMessageSanitizerNull

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineMessageSanitizerNull.h, строка 23 · prototype

```
FMessageSanitizerNull::FMessageSanitizerNull()
```

[Разбор связанной реализации](symbols-0556.md#sym-555240)

<a id="sym-555254"></a>

## FMessageSanitizerNull::~FMessageSanitizerNull

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineMessageSanitizerNull.h, строка 24 · prototype

```
FMessageSanitizerNull::~FMessageSanitizerNull()
```

[Разбор связанной реализации](symbols-0556.md#sym-555241)

<a id="sym-555255"></a>

## FMessageSanitizerNull::PerformSanitize

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineMessageSanitizerNull.h, строка 29 · prototype

```
void FMessageSanitizerNull::PerformSanitize(const FString & RawString,FString & OutCleanString) const
```

[Разбор связанной реализации](symbols-0556.md#sym-555246)

<a id="sym-555256"></a>

## __anonfef4bb6f0111::MakeReceiptOfferEntry

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlinePurchaseInterfaceNull.cpp, строка 9 · function

```
FPurchaseReceipt::FReceiptOfferEntry __anonfef4bb6f0111::MakeReceiptOfferEntry(const FUniqueNetIdNull & NullUserId,const FString & Id,const FString & Name)
```

AST · строки 9–20

```
11 Объявляет — FPurchaseReceipt::FReceiptOfferEntry OfferEntry(FString(), Id, 1);
13 Объявляет — FPurchaseReceipt::FLineItemInfo LineItem;
14 Записывает в LineItem.ItemName значение Name
15 Записывает в LineItem.UniqueId значение Id
16 Вызывает OfferEntry.LineItems.Emplace(MoveTemp(LineItem))
19 Возвращает OfferEntry
```

<a id="sym-555257"></a>

## FOnlinePurchaseNull::FOnlinePurchaseNull

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlinePurchaseInterfaceNull.cpp, строка 25 · function

```
FOnlinePurchaseNull::FOnlinePurchaseNull(FOnlineSubsystemNull & InNullSubsystem)
```

AST · строки 25–28

```
26 Инициализирует — : NullSubsystem(InNullSubsystem)
27 Пустое тело функции.
```

<a id="sym-555258"></a>

## FOnlinePurchaseNull::~FOnlinePurchaseNull

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlinePurchaseInterfaceNull.cpp, строка 30 · function

```
FOnlinePurchaseNull::~FOnlinePurchaseNull()
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-555259"></a>

## FOnlinePurchaseNull::Tick

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlinePurchaseInterfaceNull.cpp, строка 34 · function

```
void FOnlinePurchaseNull::Tick()
```

AST · строки 34–47

```
36 Если (PendingPurchaseFailTime.IsSet() && PendingPurchaseDelegate.IsSet())
38   Если (FPlatformTime::Seconds() > PendingPurchaseFailTime.GetValue())
40     Объявляет — FOnPurchaseCheckoutComplete Delegate = MoveTemp(PendingPurchaseDelegate.GetValue());
41     Вызывает PendingPurchaseDelegate.Reset()
42     Вызывает PendingPurchaseFailTime.Reset()
44     Вызывает Delegate.ExecuteIfBound(FOnlineError(TEXT("Checkout was cancelled or timed out")), MakeShared<FPurchaseReceipt>())
```

<a id="sym-555260"></a>

## FOnlinePurchaseNull::IsAllowedToPurchase

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlinePurchaseInterfaceNull.cpp, строка 49 · function

```
bool FOnlinePurchaseNull::IsAllowedToPurchase(const FUniqueNetId & UserId)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–52

```
51 Возвращает true
```

<a id="sym-555261"></a>

## FOnlinePurchaseNull::IsAllowedToPurchase

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlinePurchaseInterfaceNull.cpp, строка 54 · function

```
bool FOnlinePurchaseNull::IsAllowedToPurchase(const FUniqueNetId & UserId,FOnlineError & Error)
```

AST · строки 54–58

```
56 Записывает в Error значение FOnlineError(EOnlineErrorResult::Success)
57 Возвращает true
```

<a id="sym-555262"></a>

## FOnlinePurchaseNull::Checkout

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlinePurchaseInterfaceNull.cpp, строка 60 · function

```
void FOnlinePurchaseNull::Checkout(const FUniqueNetId & UserId,const FPurchaseCheckoutRequest & CheckoutRequest,const FOnPurchaseCheckoutComplete & Delegate)
```

AST · строки 60–130

```
63 Объявляет — auto CallDelegateError = [this, &Delegate](FString&& ErrorMessage) { NullSubsystem.ExecuteNextTick([Delegate, MovedErrorMessage = MoveTemp(ErrorMessage)]() mutable { UE_LOG_ONLINE(Error, TEXT("%s"), *MovedErrorMessage); const TSharedRef<FPurchaseReceipt> PurchaseReceipt = MakeShared<FPurchaseReceipt>(); PurchaseReceipt->TransactionState = EPurchaseTransactionState::Failed; Delegate.ExecuteIfBound(FOnlineError(MoveTemp(MovedErrorMessage)), PurchaseReceipt); }); };
76 Если (CheckoutRequest.PurchaseOffers.Num() == 0)
78   Вызывает CallDelegateError(TEXT("FOnlinePurchaseNull::Checkout failed, there were no entries passed to purchase"))
79   Завершает вызов без значения
81 Иначе
81   Если (CheckoutRequest.PurchaseOffers.Num() != 1)
83     Вызывает CallDelegateError(TEXT("FOnlinePurchaseNull::Checkout failed, there were more than one entry passed to purchase. We currently only support one."))
84     Завершает вызов без значения
87 Вызывает check(CheckoutRequest.PurchaseOffers.IsValidIndex(0))
88 Объявляет — const FPurchaseCheckoutRequest::FPurchaseOfferEntry& Entry = CheckoutRequest.PurchaseOffers[0];
90 Если (Entry.Quantity != 1)
92   Вызывает CallDelegateError(TEXT("FOnlinePurchaseNull::Checkout failed, purchase quantity not set to one. We currently only support one."))
93   Завершает вызов без значения
96 Если (Entry.OfferId.IsEmpty())
98   Вызывает CallDelegateError(TEXT("FOnlinePurchaseNull::Checkout failed, OfferId is blank."))
99   Завершает вызов без значения
102 Объявляет — const IOnlineStoreV2Ptr NullStoreInt = NullSubsystem.GetStoreV2Interface();
104 Объявляет — TSharedPtr<FOnlineStoreOffer> NullOffer = NullStoreInt->GetOffer(Entry.OfferId);
105 Если (!NullOffer.IsValid())
107   Вызывает CallDelegateError(TEXT("FOnlinePurchaseNull::Checkout failed, Could not find corresponding offer."))
108   Завершает вызов без значения
111 Если (PendingPurchaseDelegate.IsSet())
113   Вызывает CallDelegateError(TEXT("FOnlinePurchaseNull::Checkout failed, there was another purchase in progress."))
114   Завершает вызов без значения
117 Записывает в PendingPurchaseDelegate значение Delegate
119 Объявляет — TWeakPtr<FOnlinePurchaseNull, ESPMode::ThreadSafe> WeakMe = AsShared();
120 Объявляет — const FUniqueNetIdNull& NullUserId = static_cast<const FUniqueNetIdNull&>(UserId);
122 Вызывает NullSubsystem.ExecuteNextTick([NullUserId, NullOffer, WeakMe] { FOnlinePurchaseNullPtr StrongThis = WeakMe.Pin(); if (StrongThis.IsValid()) { StrongThis->CheckoutSuccessfully(NullUserId, NullOffer); } })
```

<a id="sym-555263"></a>

## FOnlinePurchaseNull::Checkout::__anonfef4bb6f0202

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlinePurchaseInterfaceNull.cpp, строка 64 · function

```
FOnlinePurchaseNull::Checkout::__anonfef4bb6f0202(FString&& ErrorMessage)
```

Лямбда AST · строки 64–74

```
63 Захват лямбды — [this, &Delegate]
65 Вызывает NullSubsystem.ExecuteNextTick([Delegate, MovedErrorMessage = MoveTemp(ErrorMessage)]() mutable { UE_LOG_ONLINE(Error, TEXT("%s"), *MovedErrorMessage); const TSharedRef<FPurchaseReceipt> PurchaseReceipt = MakeShared<FPurchaseReceipt>(); PurchaseReceipt->TransactionState = EPurchaseTransactionState::Failed; Delegate.ExecuteIfBound(FOnlineError(MoveTemp(MovedErrorMessage)), PurchaseReceipt); })
```

<a id="sym-555264"></a>

## FOnlinePurchaseNull::Checkout::__anonfef4bb6f0202::__anonfef4bb6f0302

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlinePurchaseInterfaceNull.cpp, строка 66 · function

```
FOnlinePurchaseNull::Checkout::__anonfef4bb6f0202::__anonfef4bb6f0302()
```

Лямбда AST · строки 66–73

```
65 Захват лямбды — [Delegate, MovedErrorMessage = MoveTemp(ErrorMessage)]
67 Вызывает UE_LOG_ONLINE(Error, TEXT("%s"), *MovedErrorMessage)
69 Объявляет — const TSharedRef<FPurchaseReceipt> PurchaseReceipt = MakeShared<FPurchaseReceipt>();
70 Записывает в PurchaseReceipt->TransactionState значение EPurchaseTransactionState::Failed
72 Вызывает Delegate.ExecuteIfBound(FOnlineError(MoveTemp(MovedErrorMessage)), PurchaseReceipt)
```

<a id="sym-555265"></a>

## FOnlinePurchaseNull::Checkout::__anonfef4bb6f0402

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlinePurchaseInterfaceNull.cpp, строка 123 · function

```
FOnlinePurchaseNull::Checkout::__anonfef4bb6f0402
```

Лямбда AST · строки 123–129

```
122 Захват лямбды — [NullUserId, NullOffer, WeakMe]
124 Объявляет — FOnlinePurchaseNullPtr StrongThis = WeakMe.Pin();
125 Если (StrongThis.IsValid())
127   Вызывает StrongThis->CheckoutSuccessfully(NullUserId, NullOffer)
```

<a id="sym-555266"></a>

## FOnlinePurchaseNull::CheckoutSuccessfully

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlinePurchaseInterfaceNull.cpp, строка 132 · function

```
void FOnlinePurchaseNull::CheckoutSuccessfully(const FUniqueNetIdNull & UserId,TSharedPtr<FOnlineStoreOffer> Offer)
```

AST · строки 132–148

```
135 Объявляет — TArray<FPurchaseReceipt>& UserReceipts = UserFakeReceipts.FindOrAdd(UserId);
136 Объявляет — FPurchaseReceipt& PurchaseReceipt = UserReceipts.Emplace_GetRef();
137 Вызывает PurchaseReceipt.AddReceiptOffer(MakeReceiptOfferEntry(UserId, Offer->OfferId, Offer->Title.ToString()))
139 Вызывает check(PendingPurchaseDelegate.IsSet())
142 Объявляет — FOnPurchaseCheckoutComplete Delegate = MoveTemp(PendingPurchaseDelegate.GetValue());
143 Вызывает PendingPurchaseDelegate.Reset()
144 Вызывает PendingPurchaseFailTime.Reset()
147 Вызывает Delegate.ExecuteIfBound(FOnlineError(true), MakeShared<FPurchaseReceipt>(PurchaseReceipt))
```

<a id="sym-555267"></a>

## FOnlinePurchaseNull::Checkout

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlinePurchaseInterfaceNull.cpp, строка 150 · function

```
void FOnlinePurchaseNull::Checkout(const FUniqueNetId & UserId,const FPurchaseCheckoutRequest & CheckoutRequest,const FOnPurchaseReceiptlessCheckoutComplete & Delegate)
```

AST · строки 150–217

```
153 Объявляет — auto CallDelegateError = [this, &Delegate](FString&& ErrorMessage) { NullSubsystem.ExecuteNextTick([Delegate, MovedErrorMessage = MoveTemp(ErrorMessage)]() mutable { UE_LOG_ONLINE(Error, TEXT("%s"), *MovedErrorMessage); Delegate.ExecuteIfBound(FOnlineError(MoveTemp(MovedErrorMessage))); }); };
163 Если (CheckoutRequest.PurchaseOffers.Num() == 0)
165   Вызывает CallDelegateError(TEXT("FOnlinePurchaseNull::Checkout failed, there were no entries passed to purchase"))
166   Завершает вызов без значения
168 Иначе
168   Если (CheckoutRequest.PurchaseOffers.Num() != 1)
170     Вызывает CallDelegateError(TEXT("FOnlinePurchaseNull::Checkout failed, there were more than one entry passed to purchase. We currently only support one."))
171     Завершает вызов без значения
174 Вызывает check(CheckoutRequest.PurchaseOffers.IsValidIndex(0))
175 Объявляет — const FPurchaseCheckoutRequest::FPurchaseOfferEntry& Entry = CheckoutRequest.PurchaseOffers[0];
177 Если (Entry.Quantity != 1)
179   Вызывает CallDelegateError(TEXT("FOnlinePurchaseNull::Checkout failed, purchase quantity not set to one. We currently only support one."))
180   Завершает вызов без значения
183 Если (Entry.OfferId.IsEmpty())
185   Вызывает CallDelegateError(TEXT("FOnlinePurchaseNull::Checkout failed, OfferId is blank."))
186   Завершает вызов без значения
189 Объявляет — const IOnlineStoreV2Ptr NullStoreInt = NullSubsystem.GetStoreV2Interface();
191 Объявляет — TSharedPtr<FOnlineStoreOffer> NullOffer = NullStoreInt->GetOffer(Entry.OfferId);
192 Если (!NullOffer.IsValid())
194   Вызывает CallDelegateError(TEXT("FOnlinePurchaseNull::Checkout failed, Could not find corresponding offer."))
195   Завершает вызов без значения
198 Если (PendingPurchaseHandle.IsValid())
200   Вызывает CallDelegateError(TEXT("FOnlinePurchaseNull::Checkout failed, there was another purchase in progress."))
201   Завершает вызов без значения
204 Записывает в PendingPurchaseHandle значение Delegate.GetHandle()
206 Объявляет — TWeakPtr<FOnlinePurchaseNull, ESPMode::ThreadSafe> WeakMe = AsShared();
207 Объявляет — const FUniqueNetIdNull& NullUserId = static_cast<const FUniqueNetIdNull&>(UserId);
209 Вызывает NullSubsystem.ExecuteNextTick([NullUserId, WeakMe, Delegate] { FOnlinePurchaseNullPtr StrongThis = WeakMe.Pin(); if (StrongThis.IsValid()) { StrongThis->CheckoutSuccessfully(NullUserId, Delegate); } })
```

<a id="sym-555268"></a>

## FOnlinePurchaseNull::Checkout::__anonfef4bb6f0502

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlinePurchaseInterfaceNull.cpp, строка 154 · function

```
FOnlinePurchaseNull::Checkout::__anonfef4bb6f0502(FString&& ErrorMessage)
```

Лямбда AST · строки 154–161

```
153 Захват лямбды — [this, &Delegate]
155 Вызывает NullSubsystem.ExecuteNextTick([Delegate, MovedErrorMessage = MoveTemp(ErrorMessage)]() mutable { UE_LOG_ONLINE(Error, TEXT("%s"), *MovedErrorMessage); Delegate.ExecuteIfBound(FOnlineError(MoveTemp(MovedErrorMessage))); })
```

<a id="sym-555269"></a>

## FOnlinePurchaseNull::Checkout::__anonfef4bb6f0502::__anonfef4bb6f0602

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlinePurchaseInterfaceNull.cpp, строка 156 · function

```
FOnlinePurchaseNull::Checkout::__anonfef4bb6f0502::__anonfef4bb6f0602()
```

Лямбда AST · строки 156–160

```
155 Захват лямбды — [Delegate, MovedErrorMessage = MoveTemp(ErrorMessage)]
157 Вызывает UE_LOG_ONLINE(Error, TEXT("%s"), *MovedErrorMessage)
159 Вызывает Delegate.ExecuteIfBound(FOnlineError(MoveTemp(MovedErrorMessage)))
```

<a id="sym-555270"></a>

## FOnlinePurchaseNull::Checkout::__anonfef4bb6f0702

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlinePurchaseInterfaceNull.cpp, строка 210 · function

```
FOnlinePurchaseNull::Checkout::__anonfef4bb6f0702
```

Лямбда AST · строки 210–216

```
209 Захват лямбды — [NullUserId, WeakMe, Delegate]
211 Объявляет — FOnlinePurchaseNullPtr StrongThis = WeakMe.Pin();
212 Если (StrongThis.IsValid())
214   Вызывает StrongThis->CheckoutSuccessfully(NullUserId, Delegate)
```

<a id="sym-555271"></a>

## FOnlinePurchaseNull::CheckoutSuccessfully

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlinePurchaseInterfaceNull.cpp, строка 219 · function

```
void FOnlinePurchaseNull::CheckoutSuccessfully(const FUniqueNetIdNull & UserId,FOnPurchaseReceiptlessCheckoutComplete Delegate)
```

AST · строки 219–227

```
222 Вызывает check(PendingPurchaseHandle.IsValid())
223 Вызывает PendingPurchaseHandle.Reset()
226 Вызывает Delegate.ExecuteIfBound(FOnlineError(EOnlineErrorResult::Success))
```

<a id="sym-555272"></a>

## FOnlinePurchaseNull::FinalizePurchase

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlinePurchaseInterfaceNull.cpp, строка 229 · function

```
void FOnlinePurchaseNull::FinalizePurchase(const FUniqueNetId & UserId,const FString & ReceiptId)
```

AST · строки 229–249

```
231 Объявляет — const FUniqueNetIdNull& NullUserId = static_cast<const FUniqueNetIdNull&>(UserId);
232 Объявляет — TArray<FPurchaseReceipt>* UserReceipts = UserFakeReceipts.Find(NullUserId);
233 Если (UserReceipts)
235   Перебор — for (const FPurchaseReceipt& UserReceipt : *UserReceipts)
237     Перебор — for (const FPurchaseReceipt::FReceiptOfferEntry& ReceiptOffer : UserReceipt.ReceiptOffers)
239       Если (ReceiptOffer.OfferId == ReceiptId)
241         Вызывает UE_LOG_ONLINE(Log, TEXT("Consumption of Entitlement %s completed was successful"), *ReceiptId)
242         Завершает вызов без значения
248 Вызывает UE_LOG_ONLINE(Verbose, TEXT("Didn't find receipt with id %s"), *ReceiptId)
```

<a id="sym-555273"></a>

## FOnlinePurchaseNull::RedeemCode

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlinePurchaseInterfaceNull.cpp, строка 251 · function

```
void FOnlinePurchaseNull::RedeemCode(const FUniqueNetId & UserId,const FRedeemCodeRequest & RedeemCodeRequest,const FOnPurchaseRedeemCodeComplete & Delegate)
```

AST · строки 251–271

```
253 Объявляет — TWeakPtr<FOnlinePurchaseNull, ESPMode::ThreadSafe> WeakMe = AsShared();
254 Объявляет — const FUniqueNetIdNull& NullUserId = static_cast<const FUniqueNetIdNull&>(UserId);
256 Вызывает NullSubsystem.ExecuteNextTick([NullUserId, WeakMe, RedeemCodeRequest, Delegate] { FOnlinePurchaseNullPtr StrongThis = WeakMe.Pin(); if (StrongThis.IsValid()) { UE_LOG_ONLINE(Log, TEXT("FOnlinePurchaseNull::RedeemCode redeemed successfully")); // Cache this receipt TArray<FPurchaseReceipt>& UserReceipts = StrongThis->UserFakeReceipts.FindOrAdd(NullUserId); FPurchaseReceipt& PurchaseReceipt = UserReceipts.Emplace_GetRef(); PurchaseReceipt.AddReceiptOffer(MakeReceiptOfferEntry(NullUserId, RedeemCodeRequest.Code, RedeemCodeRequest.Code)); Delegate.ExecuteIfBound(FOnlineError(true), MakeShared<FPurchaseReceipt>(PurchaseReceipt)); } })
```

<a id="sym-555274"></a>

## FOnlinePurchaseNull::RedeemCode::__anonfef4bb6f0802

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlinePurchaseInterfaceNull.cpp, строка 257 · function

```
FOnlinePurchaseNull::RedeemCode::__anonfef4bb6f0802
```

Лямбда AST · строки 257–270

```
256 Захват лямбды — [NullUserId, WeakMe, RedeemCodeRequest, Delegate]
258 Объявляет — FOnlinePurchaseNullPtr StrongThis = WeakMe.Pin();
259 Если (StrongThis.IsValid())
261   Вызывает UE_LOG_ONLINE(Log, TEXT("FOnlinePurchaseNull::RedeemCode redeemed successfully"))
264   Объявляет — TArray<FPurchaseReceipt>& UserReceipts = StrongThis->UserFakeReceipts.FindOrAdd(NullUserId);
265   Объявляет — FPurchaseReceipt& PurchaseReceipt = UserReceipts.Emplace_GetRef();
266   Вызывает PurchaseReceipt.AddReceiptOffer(MakeReceiptOfferEntry(NullUserId, RedeemCodeRequest.Code, RedeemCodeRequest.Code))
268   Вызывает Delegate.ExecuteIfBound(FOnlineError(true), MakeShared<FPurchaseReceipt>(PurchaseReceipt))
```

<a id="sym-555275"></a>

## FOnlinePurchaseNull::QueryReceipts

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlinePurchaseInterfaceNull.cpp, строка 273 · function

```
void FOnlinePurchaseNull::QueryReceipts(const FUniqueNetId & UserId,bool bRestoreReceipts,const FOnQueryReceiptsComplete & Delegate)
```

AST · строки 273–291

```
275 Объявляет — const FUniqueNetIdNull& NullUserId = static_cast<const FUniqueNetIdNull&>(UserId);
276 Если (!NullUserId.IsValid())
278   Вызывает NullSubsystem.ExecuteNextTick([Delegate] { UE_LOG_ONLINE(Error, TEXT("FOnlinePurchaseNull::QueryReceipts user is invalid")); Delegate.ExecuteIfBound(FOnlineError(TEXT("User is invalid"))); })
284   Завершает вызов без значения
287 Вызывает NullSubsystem.ExecuteNextTick([Delegate] { Delegate.ExecuteIfBound(FOnlineError(true)); })
```

<a id="sym-555276"></a>

## FOnlinePurchaseNull::QueryReceipts::__anonfef4bb6f0902

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlinePurchaseInterfaceNull.cpp, строка 279 · function

```
FOnlinePurchaseNull::QueryReceipts::__anonfef4bb6f0902
```

Лямбда AST · строки 279–283

```
278 Захват лямбды — [Delegate]
280 Вызывает UE_LOG_ONLINE(Error, TEXT("FOnlinePurchaseNull::QueryReceipts user is invalid"))
282 Вызывает Delegate.ExecuteIfBound(FOnlineError(TEXT("User is invalid")))
```

<a id="sym-555277"></a>

## FOnlinePurchaseNull::QueryReceipts::__anonfef4bb6f0a02

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlinePurchaseInterfaceNull.cpp, строка 288 · function

```
FOnlinePurchaseNull::QueryReceipts::__anonfef4bb6f0a02
```

Лямбда AST · строки 288–290

```
287 Захват лямбды — [Delegate]
289 Вызывает Delegate.ExecuteIfBound(FOnlineError(true))
```

<a id="sym-555278"></a>

## FOnlinePurchaseNull::GetReceipts

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlinePurchaseInterfaceNull.cpp, строка 293 · function

```
void FOnlinePurchaseNull::GetReceipts(const FUniqueNetId & UserId,TArray<FPurchaseReceipt> & OutReceipts) const
```

AST · строки 293–306

```
295 Объявляет — const FUniqueNetIdNull& NullUserId = static_cast<const FUniqueNetIdNull&>(UserId);
297 Объявляет — const TArray<FPurchaseReceipt>* FoundReceipts = UserFakeReceipts.Find(NullUserId);
298 Если (FoundReceipts == nullptr)
300   Вызывает OutReceipts.Empty()
302 Иначе
304   Записывает в OutReceipts значение *FoundReceipts
```

<a id="sym-555279"></a>

## FOnlinePurchaseNull::FinalizeReceiptValidationInfo

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlinePurchaseInterfaceNull.cpp, строка 308 · function

```
void FOnlinePurchaseNull::FinalizeReceiptValidationInfo(const FUniqueNetId & UserId,FString & InReceiptValidationInfo,const FOnFinalizeReceiptValidationInfoComplete & Delegate)
```

AST · строки 308–311

```
309 Пустое тело функции.
```

<a id="sym-555280"></a>

## FOnlinePurchaseNull::FOnlinePurchaseNull

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlinePurchaseInterfaceNull.h, строка 17 · prototype

```
FOnlinePurchaseNull::FOnlinePurchaseNull(FOnlineSubsystemNull & InNullSubsystem)
```

[Разбор связанной реализации](symbols-0556.md#sym-555257)

<a id="sym-555281"></a>

## FOnlinePurchaseNull::~FOnlinePurchaseNull

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlinePurchaseInterfaceNull.h, строка 18 · prototype

```
FOnlinePurchaseNull::~FOnlinePurchaseNull()
```

[Разбор связанной реализации](symbols-0556.md#sym-555258)

<a id="sym-555282"></a>

## FOnlinePurchaseNull::Tick

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlinePurchaseInterfaceNull.h, строка 20 · prototype

```
void FOnlinePurchaseNull::Tick()
```

[Разбор связанной реализации](symbols-0556.md#sym-555259)

<a id="sym-555283"></a>

## FOnlinePurchaseNull::IsAllowedToPurchase

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlinePurchaseInterfaceNull.h, строка 24 · prototype

```
bool FOnlinePurchaseNull::IsAllowedToPurchase(const FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0556.md#sym-555260)

Комментарий исходника

```
~ Begin IOnlinePurchase Interface
```

<a id="sym-555284"></a>

## FOnlinePurchaseNull::IsAllowedToPurchase

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlinePurchaseInterfaceNull.h, строка 25 · prototype

```
bool FOnlinePurchaseNull::IsAllowedToPurchase(const FUniqueNetId & UserId,FOnlineError & Error)
```

[Разбор связанной реализации](symbols-0556.md#sym-555261)

<a id="sym-555285"></a>

## FOnlinePurchaseNull::Checkout

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlinePurchaseInterfaceNull.h, строка 26 · prototype

```
void FOnlinePurchaseNull::Checkout(const FUniqueNetId & UserId,const FPurchaseCheckoutRequest & CheckoutRequest,const FOnPurchaseCheckoutComplete & Delegate)
```

[Разбор связанной реализации](symbols-0556.md#sym-555262)

<a id="sym-555286"></a>

## FOnlinePurchaseNull::Checkout

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlinePurchaseInterfaceNull.h, строка 27 · prototype

```
void FOnlinePurchaseNull::Checkout(const FUniqueNetId & UserId,const FPurchaseCheckoutRequest & CheckoutRequest,const FOnPurchaseReceiptlessCheckoutComplete & Delegate)
```

[Разбор связанной реализации](symbols-0556.md#sym-555267)

<a id="sym-555287"></a>

## FOnlinePurchaseNull::FinalizePurchase

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlinePurchaseInterfaceNull.h, строка 28 · prototype

```
void FOnlinePurchaseNull::FinalizePurchase(const FUniqueNetId & UserId,const FString & ReceiptId)
```

[Разбор связанной реализации](symbols-0556.md#sym-555272)

<a id="sym-555288"></a>

## FOnlinePurchaseNull::RedeemCode

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlinePurchaseInterfaceNull.h, строка 29 · prototype

```
void FOnlinePurchaseNull::RedeemCode(const FUniqueNetId & UserId,const FRedeemCodeRequest & RedeemCodeRequest,const FOnPurchaseRedeemCodeComplete & Delegate)
```

[Разбор связанной реализации](symbols-0556.md#sym-555273)

<a id="sym-555289"></a>

## FOnlinePurchaseNull::QueryReceipts

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlinePurchaseInterfaceNull.h, строка 30 · prototype

```
void FOnlinePurchaseNull::QueryReceipts(const FUniqueNetId & UserId,bool bRestoreReceipts,const FOnQueryReceiptsComplete & Delegate)
```

[Разбор связанной реализации](symbols-0556.md#sym-555275)

<a id="sym-555290"></a>

## FOnlinePurchaseNull::GetReceipts

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlinePurchaseInterfaceNull.h, строка 31 · prototype

```
void FOnlinePurchaseNull::GetReceipts(const FUniqueNetId & UserId,TArray<FPurchaseReceipt> & OutReceipts) const
```

[Разбор связанной реализации](symbols-0556.md#sym-555278)

<a id="sym-555291"></a>

## FOnlinePurchaseNull::FinalizeReceiptValidationInfo

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlinePurchaseInterfaceNull.h, строка 32 · prototype

```
void FOnlinePurchaseNull::FinalizeReceiptValidationInfo(const FUniqueNetId & UserId,FString & InReceiptValidationInfo,const FOnFinalizeReceiptValidationInfoComplete & Delegate)
```

[Разбор связанной реализации](symbols-0556.md#sym-555279)

<a id="sym-555292"></a>

## FOnlinePurchaseNull::CheckoutSuccessfully

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlinePurchaseInterfaceNull.h, строка 37 · prototype

```
void FOnlinePurchaseNull::CheckoutSuccessfully(const FUniqueNetIdNull & UserId,FOnPurchaseReceiptlessCheckoutComplete Delegate)
```

[Разбор связанной реализации](symbols-0556.md#sym-555271)

<a id="sym-555293"></a>

## FOnlineSessionInfoNull::FOnlineSessionInfoNull

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 20 · function

```
FOnlineSessionInfoNull::FOnlineSessionInfoNull()
```

AST · строки 20–24

```
20 Инициализирует — : HostAddr(NULL), SessionId(FUniqueNetIdNull::EmptyId())
23 Пустое тело функции.
```

<a id="sym-555294"></a>

## FOnlineSessionInfoNull::Init

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 26 · function

```
void FOnlineSessionInfoNull::Init(const FOnlineSubsystemNull & Subsystem)
```

AST · строки 26–53

```
29 Объявляет — bool bCanBindAll;
30 Записывает в HostAddr значение ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetLocalHostAddr(*GLog, bCanBindAll)
36 Объявляет — uint32 HostIp = 0;
37 Вызывает HostAddr->GetIp(HostIp)
39 Если ((HostIp & 0xff000000) == 0x7f000000)
41   Вызывает HostAddr->SetIp(0x7f000001)
45 Ветка препроцессора — #if WITH_ENGINE
47   Вызывает HostAddr->SetPort(GetPortFromNetDriver(Subsystem.GetInstanceName()))
50 Объявляет — FGuid OwnerGuid;
51 Вызывает FPlatformMisc::CreateGuid(OwnerGuid)
52 Записывает в SessionId значение FUniqueNetIdNull::Create(OwnerGuid.ToString())
```

<a id="sym-555295"></a>

## FOnlineAsyncTaskNullEndSession::FOnlineAsyncTaskNullEndSession

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 65 · function

```
FOnlineAsyncTaskNullEndSession::FOnlineAsyncTaskNullEndSession(class FOnlineSubsystemNull * InSubsystem,FName InSessionName)
```

AST · строки 65–69

```
65 Инициализирует — : FOnlineAsyncTaskBasic(InSubsystem), SessionName(InSessionName)
68 Пустое тело функции.
```

<a id="sym-555296"></a>

## FOnlineAsyncTaskNullEndSession::~FOnlineAsyncTaskNullEndSession

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 71 · function

```
FOnlineAsyncTaskNullEndSession::~FOnlineAsyncTaskNullEndSession()
```

AST · строки 71–73

```
72 Пустое тело функции.
```

<a id="sym-555297"></a>

## FOnlineAsyncTaskNullEndSession::ToString

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 78 · function

```
FString FOnlineAsyncTaskNullEndSession::ToString() const
```

AST · строки 78–81

```
80 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskNullEndSession bWasSuccessful: %d SessionName: %s"), WasSuccessful(), *SessionName.ToString())
```

<a id="sym-555298"></a>

## FOnlineAsyncTaskNullEndSession::Tick

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 87 · function

```
void FOnlineAsyncTaskNullEndSession::Tick()
```

AST · строки 87–91

```
89 Записывает в bIsComplete значение true
90 Записывает в bWasSuccessful значение true
```

<a id="sym-555299"></a>

## FOnlineAsyncTaskNullEndSession::Finalize

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 97 · function

```
void FOnlineAsyncTaskNullEndSession::Finalize()
```

AST · строки 97–105

```
99 Объявляет — IOnlineSessionPtr SessionInt = Subsystem->GetSessionInterface();
100 Объявляет — FNamedOnlineSession* Session = SessionInt->GetNamedSession(SessionName);
101 Если (Session)
103   Записывает в Session->SessionState значение EOnlineSessionState::Ended
```

<a id="sym-555300"></a>

## FOnlineAsyncTaskNullEndSession::TriggerDelegates

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 110 · function

```
void FOnlineAsyncTaskNullEndSession::TriggerDelegates()
```

AST · строки 110–117

```
112 Объявляет — IOnlineSessionPtr SessionInt = Subsystem->GetSessionInterface();
113 Если (SessionInt.IsValid())
115   Вызывает SessionInt->TriggerOnEndSessionCompleteDelegates(SessionName, bWasSuccessful)
```

<a id="sym-555301"></a>

## FOnlineAsyncTaskNullDestroySession::FOnlineAsyncTaskNullDestroySession

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 130 · function

```
FOnlineAsyncTaskNullDestroySession::FOnlineAsyncTaskNullDestroySession(class FOnlineSubsystemNull * InSubsystem,FName InSessionName)
```

AST · строки 130–134

```
130 Инициализирует — : FOnlineAsyncTaskBasic(InSubsystem), SessionName(InSessionName)
133 Пустое тело функции.
```

<a id="sym-555302"></a>

## FOnlineAsyncTaskNullDestroySession::~FOnlineAsyncTaskNullDestroySession

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 136 · function

```
FOnlineAsyncTaskNullDestroySession::~FOnlineAsyncTaskNullDestroySession()
```

AST · строки 136–138

```
137 Пустое тело функции.
```

<a id="sym-555303"></a>

## FOnlineAsyncTaskNullDestroySession::ToString

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 143 · function

```
FString FOnlineAsyncTaskNullDestroySession::ToString() const
```

AST · строки 143–146

```
145 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskNullDestroySession bWasSuccessful: %d SessionName: %s"), WasSuccessful(), *SessionName.ToString())
```

<a id="sym-555304"></a>

## FOnlineAsyncTaskNullDestroySession::Tick

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 152 · function

```
void FOnlineAsyncTaskNullDestroySession::Tick()
```

AST · строки 152–156

```
154 Записывает в bIsComplete значение true
155 Записывает в bWasSuccessful значение true
```

<a id="sym-555305"></a>

## FOnlineAsyncTaskNullDestroySession::Finalize

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 162 · function

```
void FOnlineAsyncTaskNullDestroySession::Finalize()
```

AST · строки 162–173

```
164 Объявляет — IOnlineSessionPtr SessionInt = Subsystem->GetSessionInterface();
165 Если (SessionInt.IsValid())
167   Объявляет — FNamedOnlineSession* Session = SessionInt->GetNamedSession(SessionName);
168   Если (Session)
170     Вызывает SessionInt->RemoveNamedSession(SessionName)
```

<a id="sym-555306"></a>

## FOnlineAsyncTaskNullDestroySession::TriggerDelegates

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 178 · function

```
void FOnlineAsyncTaskNullDestroySession::TriggerDelegates()
```

AST · строки 178–185

```
180 Объявляет — IOnlineSessionPtr SessionInt = Subsystem->GetSessionInterface();
181 Если (SessionInt.IsValid())
183   Вызывает SessionInt->TriggerOnDestroySessionCompleteDelegates(SessionName, bWasSuccessful)
```

<a id="sym-555307"></a>

## FOnlineSessionNull::CreateSession

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 188 · function

```
bool FOnlineSessionNull::CreateSession(int32 HostingPlayerNum,FName SessionName,const FOnlineSessionSettings & NewSessionSettings)
```

AST · строки 188–255

```
190 Объявляет — uint32 Result = ONLINE_FAIL;
193 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
194 Если (Session == NULL)
197   Записывает в Session значение AddNamedSession(SessionName, NewSessionSettings)
198   Вызывает check(Session)
199   Записывает в Session->bHosting значение true
200   Записывает в Session->SessionState значение EOnlineSessionState::Creating
201   Записывает в Session->NumOpenPrivateConnections значение NewSessionSettings.NumPrivateConnections
202   Записывает в Session->NumOpenPublicConnections значение NewSessionSettings.NumPublicConnections
204   Записывает в Session->HostingPlayerNum значение HostingPlayerNum
206   Вызывает check(NullSubsystem)
207   Объявляет — IOnlineIdentityPtr Identity = NullSubsystem->GetIdentityInterface();
208   Если (Identity.IsValid())
210     Записывает в Session->OwningUserId значение Identity->GetUniquePlayerId(HostingPlayerNum)
211     Записывает в Session->OwningUserName значение Identity->GetPlayerNickname(HostingPlayerNum)
215   Если (!Session->OwningUserId.IsValid())
217     Записывает в Session->OwningUserId значение FUniqueNetIdNull::Create(FString::Printf(TEXT("%d"), HostingPlayerNum))
218     Записывает в Session->OwningUserName значение FString(TEXT("NullUser"))
222   Объявляет — FOnlineSessionInfoNull* NewSessionInfo = new FOnlineSessionInfoNull();
223   Вызывает NewSessionInfo->Init(*NullSubsystem)
224   Записывает в Session->SessionInfo значение MakeShareable(NewSessionInfo)
226   Записывает в Result значение UpdateLANStatus()
228   Если (Result != ONLINE_IO_PENDING)
231     Записывает в Session->SessionState значение EOnlineSessionState::Pending
233     Если (Result != ONLINE_SUCCESS)
236       Вызывает RemoveNamedSession(SessionName)
238     Иначе
240       Вызывает RegisterLocalPlayers(Session)
244 Иначе
246   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Cannot create session '%s': session already exists."), *SessionName.ToString())
249 Если (Result != ONLINE_IO_PENDING)
251   Вызывает TriggerOnCreateSessionCompleteDelegates(SessionName, (Result == ONLINE_SUCCESS))
254 Возвращает Result == ONLINE_IO_PENDING || Result == ONLINE_SUCCESS
```

<a id="sym-555308"></a>

## FOnlineSessionNull::CreateSession

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 257 · function

```
bool FOnlineSessionNull::CreateSession(const FUniqueNetId & HostingPlayerId,FName SessionName,const FOnlineSessionSettings & NewSessionSettings)
```

Возвращает результат CreateSession с аргументами 0, SessionName, NewSessionSettings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–261

```
260 Возвращает CreateSession(0, SessionName, NewSessionSettings)
```

<a id="sym-555309"></a>

## FOnlineSessionNull::NeedsToAdvertise

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 263 · function

```
bool FOnlineSessionNull::NeedsToAdvertise()
```

AST · строки 263–279

```
265 Объявляет — UE::TScopeLock ScopeLock(SessionLock);
267 Объявляет — bool bResult = false;
268 Цикл — for (int32 SessionIdx=0; SessionIdx < Sessions.Num(); SessionIdx++)
270   Объявляет — FNamedOnlineSession& Session = Sessions[SessionIdx];
271   Если (NeedsToAdvertise(Session))
273     Записывает в bResult значение true
274     Выходит из ближайшего цикла или switch — break;
278 Возвращает bResult
```

<a id="sym-555310"></a>

## FOnlineSessionNull::NeedsToAdvertise

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 281 · function

```
bool FOnlineSessionNull::NeedsToAdvertise(FNamedOnlineSession & Session)
```

AST · строки 281–299

```
288 Возвращает Session.SessionSettings.bShouldAdvertise && IsHost(Session) && ( ( Session.SessionSettings.bIsLANMatch && (Session.SessionState != EOnlineSessionState::InProgress || (Session.SessionSettings.bAllowJoinInProgress && Session.NumOpenPublicConnections > 0)) ) || ( Session.SessionSettings.bAllowJoinViaPresence || Session.SessionSettings.bAllowJoinViaPresenceFriendsOnly ) )
```

<a id="sym-555311"></a>

## FOnlineSessionNull::IsSessionJoinable

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 301 · function

```
bool FOnlineSessionNull::IsSessionJoinable(const FNamedOnlineSession & Session) const
```

AST · строки 301–316

```
303 Объявляет — const FOnlineSessionSettings& Settings = Session.SessionSettings;
306 Объявляет — const bool bIsAdvertised = Settings.bShouldAdvertise || Settings.bIsLANMatch;
307 Объявляет — const bool bIsMatchInProgress = Session.SessionState == EOnlineSessionState::InProgress;
309 Объявляет — const bool bJoinableFromProgress = (!bIsMatchInProgress || Settings.bAllowJoinInProgress);
311 Объявляет — const bool bAreSpacesAvailable = Session.NumOpenPublicConnections > 0;
315 Возвращает bIsAdvertised && bJoinableFromProgress && bAreSpacesAvailable
```

<a id="sym-555312"></a>

## FOnlineSessionNull::UpdateLANStatus

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 319 · function

```
uint32 FOnlineSessionNull::UpdateLANStatus()
```

AST · строки 319–347

```
321 Объявляет — uint32 Result = ONLINE_SUCCESS;
323 Если ( NeedsToAdvertise() )
326   Если (LANSessionManager.GetBeaconState() == ELanBeaconState::NotUsingLanBeacon)
328     Объявляет — FOnValidQueryPacketDelegate QueryPacketDelegate = FOnValidQueryPacketDelegate::CreateRaw(this, &FOnlineSessionNull::OnValidQueryPacketReceived);
329     Если (!LANSessionManager.Host(QueryPacketDelegate))
331       Записывает в Result значение ONLINE_FAIL
333       Вызывает LANSessionManager.StopLANSession()
337 Иначе
339   Если (LANSessionManager.GetBeaconState() != ELanBeaconState::Searching)
342     Вызывает LANSessionManager.StopLANSession()
346 Возвращает Result
```

<a id="sym-555313"></a>

## FOnlineSessionNull::StartSession

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 349 · function

```
bool FOnlineSessionNull::StartSession(FName SessionName)
```

AST · строки 349–383

```
351 Объявляет — uint32 Result = ONLINE_FAIL;
353 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
354 Если (Session)
357   Если (Session->SessionState == EOnlineSessionState::Pending || Session->SessionState == EOnlineSessionState::Ended)
361     Записывает в Result значение UpdateLANStatus()
362     Записывает в Session->SessionState значение EOnlineSessionState::InProgress
364   Иначе
366     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Can't start an online session (%s) in state %s"), *SessionName.ToString(), EOnlineSessionState::ToString(Session->SessionState))
371 Иначе
373   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Can't start an online game for session (%s) that hasn't been created"), *SessionName.ToString())
376 Если (Result != ONLINE_IO_PENDING)
379   Вызывает TriggerOnStartSessionCompleteDelegates(SessionName, (Result == ONLINE_SUCCESS) ? true : false)
382 Возвращает Result == ONLINE_SUCCESS || Result == ONLINE_IO_PENDING
```

<a id="sym-555314"></a>

## FOnlineSessionNull::UpdateSession

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 385 · function

```
bool FOnlineSessionNull::UpdateSession(FName SessionName,FOnlineSessionSettings & UpdatedSessionSettings,bool bShouldRefreshOnlineData)
```

AST · строки 385–399

```
387 Объявляет — bool bWasSuccessful = true;
390 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
391 Если (Session)
394   Записывает в Session->SessionSettings значение UpdatedSessionSettings
395   Вызывает TriggerOnUpdateSessionCompleteDelegates(SessionName, bWasSuccessful)
398 Возвращает bWasSuccessful
```

<a id="sym-555315"></a>

## FOnlineSessionNull::EndSession

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 401 · function

```
bool FOnlineSessionNull::EndSession(FName SessionName)
```

AST · строки 401–441

```
403 Объявляет — uint32 Result = ONLINE_FAIL;
406 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
407 Если (Session)
410   Если (Session->SessionState == EOnlineSessionState::InProgress)
412     Записывает в Session->SessionState значение EOnlineSessionState::Ended
415     Записывает в Result значение UpdateLANStatus()
417   Иначе
419     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Can't end session (%s) in state %s"), *SessionName.ToString(), EOnlineSessionState::ToString(Session->SessionState))
424 Иначе
426   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Can't end an online game for session (%s) that hasn't been created"), *SessionName.ToString())
430 Если (Result != ONLINE_IO_PENDING)
432   Если (Session)
434     Записывает в Session->SessionState значение EOnlineSessionState::Ended
437   Вызывает TriggerOnEndSessionCompleteDelegates(SessionName, (Result == ONLINE_SUCCESS) ? true : false)
440 Возвращает Result == ONLINE_SUCCESS || Result == ONLINE_IO_PENDING
```

<a id="sym-555316"></a>

## FOnlineSessionNull::DestroySession

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 443 · function

```
bool FOnlineSessionNull::DestroySession(FName SessionName,const FOnDestroySessionCompleteDelegate & CompletionDelegate)
```

AST · строки 443–485

```
445 Объявляет — uint32 Result = ONLINE_FAIL;
447 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
448 Если (Session)
451   Вызывает RemoveNamedSession(Session->SessionName)
453   Записывает в Result значение UpdateLANStatus()
455 Иначе
457   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Can't destroy a null online session (%s)"), *SessionName.ToString())
460 Ветка препроцессора — #if WITH_ENGINE
461   Если (GetNumSessions() == 0)
463     Объявляет — IOnlineVoicePtr VoiceInt = NullSubsystem->GetVoiceInterface();
464     Если (VoiceInt.IsValid())
466       Если (!NullSubsystem->IsDedicated())
469         Вызывает VoiceInt->UnregisterLocalTalkers()
473       Вызывает VoiceInt->RemoveAllRemoteTalkers()
478 Если (Result != ONLINE_IO_PENDING)
480   Вызывает CompletionDelegate.ExecuteIfBound(SessionName, (Result == ONLINE_SUCCESS) ? true : false)
481   Вызывает TriggerOnDestroySessionCompleteDelegates(SessionName, (Result == ONLINE_SUCCESS) ? true : false)
484 Возвращает Result == ONLINE_SUCCESS || Result == ONLINE_IO_PENDING
```

<a id="sym-555317"></a>

## FOnlineSessionNull::IsPlayerInSession

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 487 · function

```
bool FOnlineSessionNull::IsPlayerInSession(FName SessionName,const FUniqueNetId & UniqueId)
```

Возвращает результат IsPlayerInSessionImpl с аргументами this, SessionName, UniqueId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 487–490

```
489 Возвращает IsPlayerInSessionImpl(this, SessionName, UniqueId)
```

<a id="sym-555318"></a>

## FOnlineSessionNull::StartMatchmaking

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 492 · function

```
bool FOnlineSessionNull::StartMatchmaking(const TArray<FUniqueNetIdRef> & LocalPlayers,FName SessionName,const FOnlineSessionSettings & NewSessionSettings,TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

AST · строки 492–497

```
494 Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("StartMatchmaking is not supported on this platform. Use FindSessions or FindSessionById."))
495 Вызывает TriggerOnMatchmakingCompleteDelegates(SessionName, false)
496 Возвращает false
```

<a id="sym-555319"></a>

## FOnlineSessionNull::CancelMatchmaking

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 499 · function

```
bool FOnlineSessionNull::CancelMatchmaking(int32 SearchingPlayerNum,FName SessionName)
```

AST · строки 499–504

```
501 Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("CancelMatchmaking is not supported on this platform. Use CancelFindSessions."))
502 Вызывает TriggerOnCancelMatchmakingCompleteDelegates(SessionName, false)
503 Возвращает false
```

<a id="sym-555320"></a>

## FOnlineSessionNull::CancelMatchmaking

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 506 · function

```
bool FOnlineSessionNull::CancelMatchmaking(const FUniqueNetId & SearchingPlayerId,FName SessionName)
```

AST · строки 506–511

```
508 Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("CancelMatchmaking is not supported on this platform. Use CancelFindSessions."))
509 Вызывает TriggerOnCancelMatchmakingCompleteDelegates(SessionName, false)
510 Возвращает false
```

<a id="sym-555321"></a>

## FOnlineSessionNull::FindSessions

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 513 · function

```
bool FOnlineSessionNull::FindSessions(int32 SearchingPlayerNum,const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

AST · строки 513–544

```
515 Объявляет — uint32 Return = ONLINE_FAIL;
518 Если (!CurrentSessionSearch.IsValid() && SearchSettings->SearchState != EOnlineAsyncTaskState::InProgress)
521   Вызывает SearchSettings->SearchResults.Empty()
524   Записывает в CurrentSessionSearch значение SearchSettings
527   Записывает в SessionSearchStartInSeconds значение FPlatformTime::Seconds()
530   Записывает в Return значение FindLANSession()
532   Если (Return == ONLINE_IO_PENDING)
534     Записывает в SearchSettings->SearchState значение EOnlineAsyncTaskState::InProgress
537 Иначе
539   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Ignoring game search request while one is pending"))
540   Записывает в Return значение ONLINE_IO_PENDING
543 Возвращает Return == ONLINE_SUCCESS || Return == ONLINE_IO_PENDING
```

<a id="sym-555322"></a>

## FOnlineSessionNull::FindSessions

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 546 · function

```
bool FOnlineSessionNull::FindSessions(const FUniqueNetId & SearchingPlayerId,const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

Возвращает результат FindSessions с аргументами 0, SearchSettings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 546–550

```
549 Возвращает FindSessions(0, SearchSettings)
```

<a id="sym-555323"></a>

## FOnlineSessionNull::FindSessionById

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 552 · function

```
bool FOnlineSessionNull::FindSessionById(const FUniqueNetId & SearchingUserId,const FUniqueNetId & SessionId,const FUniqueNetId & FriendId,const FOnSingleSessionResultCompleteDelegate & CompletionDelegates)
```

AST · строки 552–557

```
554 Объявляет — FOnlineSessionSearchResult EmptyResult;
555 Вызывает CompletionDelegates.ExecuteIfBound(0, false, EmptyResult)
556 Возвращает true
```

<a id="sym-555324"></a>

## FOnlineSessionNull::FindLANSession

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 559 · function

```
uint32 FOnlineSessionNull::FindLANSession()
```

AST · строки 559–583

```
561 Объявляет — uint32 Return = ONLINE_IO_PENDING;
564 Вызывает GenerateNonce((uint8*)&LANSessionManager.LanNonce, 8)
566 Объявляет — FOnValidResponsePacketDelegate ResponseDelegate = FOnValidResponsePacketDelegate::CreateRaw(this, &FOnlineSessionNull::OnValidResponsePacketReceived);
567 Объявляет — FOnSearchingTimeoutDelegate TimeoutDelegate = FOnSearchingTimeoutDelegate::CreateRaw(this, &FOnlineSessionNull::OnLANSearchTimeout);
569 Объявляет — FNboSerializeToBufferNull Packet(LAN_BEACON_MAX_PACKET_SIZE);
570 Вызывает LANSessionManager.CreateClientQueryPacket(Packet, LANSessionManager.LanNonce)
571 Если (LANSessionManager.Search(Packet, ResponseDelegate, TimeoutDelegate) == false)
573   Записывает в Return значение ONLINE_FAIL
575   Вызывает FinalizeLANSearch()
577   Записывает в CurrentSessionSearch->SearchState значение EOnlineAsyncTaskState::Failed
580   Вызывает TriggerOnFindSessionsCompleteDelegates(false)
582 Возвращает Return
```

<a id="sym-555325"></a>

## FOnlineSessionNull::CancelFindSessions

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 585 · function

```
bool FOnlineSessionNull::CancelFindSessions()
```

AST · строки 585–609

```
587 Объявляет — uint32 Return = ONLINE_FAIL;
588 Если (CurrentSessionSearch.IsValid() && CurrentSessionSearch->SearchState == EOnlineAsyncTaskState::InProgress)
591   Записывает в Return значение ONLINE_SUCCESS
593   Вызывает FinalizeLANSearch()
595   Записывает в CurrentSessionSearch->SearchState значение EOnlineAsyncTaskState::Failed
596   Записывает в CurrentSessionSearch значение NULL
598 Иначе
600   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Can't cancel a search that isn't in progress"))
603 Если (Return != ONLINE_IO_PENDING)
605   Вызывает TriggerOnCancelFindSessionsCompleteDelegates(true)
608 Возвращает Return == ONLINE_SUCCESS || Return == ONLINE_IO_PENDING
```

<a id="sym-555326"></a>

## FOnlineSessionNull::JoinSession

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 611 · function

```
bool FOnlineSessionNull::JoinSession(int32 PlayerNum,FName SessionName,const FOnlineSessionSearchResult & DesiredSession)
```

AST · строки 611–656

```
613 Объявляет — uint32 Return = ONLINE_FAIL;
614 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
616 Если (Session == NULL)
619   Записывает в Session значение AddNamedSession(SessionName, DesiredSession.Session)
620   Записывает в Session->HostingPlayerNum значение PlayerNum
623   Объявляет — FOnlineSessionInfoNull* NewSessionInfo = new FOnlineSessionInfoNull();
624   Записывает в Session->SessionInfo значение MakeShareable(NewSessionInfo)
626   Записывает в Return значение JoinLANSession(PlayerNum, Session, &DesiredSession.Session)
629   Записывает в Session->SessionSettings.bShouldAdvertise значение false
631   Если (Return != ONLINE_IO_PENDING)
633     Если (Return != ONLINE_SUCCESS)
636       Вызывает RemoveNamedSession(SessionName)
638     Иначе
640       Вызывает RegisterLocalPlayers(Session)
644 Иначе
646   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Session (%s) already exists, can't join twice"), *SessionName.ToString())
649 Если (Return != ONLINE_IO_PENDING)
652   Вызывает TriggerOnJoinSessionCompleteDelegates(SessionName, Return == ONLINE_SUCCESS ? EOnJoinSessionCompleteResult::Success : EOnJoinSessionCompleteResult::UnknownError)
655 Возвращает Return == ONLINE_SUCCESS || Return == ONLINE_IO_PENDING
```

<a id="sym-555327"></a>

## FOnlineSessionNull::JoinSession

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 658 · function

```
bool FOnlineSessionNull::JoinSession(const FUniqueNetId & PlayerId,FName SessionName,const FOnlineSessionSearchResult & DesiredSession)
```

Возвращает результат JoinSession с аргументами 0, SessionName, DesiredSession. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 658–662

```
661 Возвращает JoinSession(0, SessionName, DesiredSession)
```

<a id="sym-555328"></a>

## FOnlineSessionNull::FindFriendSession

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 664 · function

```
bool FOnlineSessionNull::FindFriendSession(int32 LocalUserNum,const FUniqueNetId & Friend)
```

AST · строки 664–670

```
667 Объявляет — TArray<FOnlineSessionSearchResult> EmptySearchResult;
668 Вызывает TriggerOnFindFriendSessionCompleteDelegates(LocalUserNum, false, EmptySearchResult)
669 Возвращает false
```

<a id="sym-555329"></a>

## FOnlineSessionNull::FindFriendSession

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 672 · function

```
bool FOnlineSessionNull::FindFriendSession(const FUniqueNetId & LocalUserId,const FUniqueNetId & Friend)
```

AST · строки 672–678

```
675 Объявляет — TArray<FOnlineSessionSearchResult> EmptySearchResult;
676 Вызывает TriggerOnFindFriendSessionCompleteDelegates(0, false, EmptySearchResult)
677 Возвращает false
```

<a id="sym-555330"></a>

## FOnlineSessionNull::FindFriendSession

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 680 · function

```
bool FOnlineSessionNull::FindFriendSession(const FUniqueNetId & LocalUserId,const TArray<FUniqueNetIdRef> & FriendList)
```

AST · строки 680–686

```
683 Объявляет — TArray<FOnlineSessionSearchResult> EmptySearchResult;
684 Вызывает TriggerOnFindFriendSessionCompleteDelegates(0, false, EmptySearchResult)
685 Возвращает false
```

<a id="sym-555331"></a>

## FOnlineSessionNull::SendSessionInviteToFriend

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 688 · function

```
bool FOnlineSessionNull::SendSessionInviteToFriend(int32 LocalUserNum,FName SessionName,const FUniqueNetId & Friend)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 688–692

```
691 Возвращает false
```

<a id="sym-555332"></a>

## FOnlineSessionNull::SendSessionInviteToFriend

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 694 · function

```
bool FOnlineSessionNull::SendSessionInviteToFriend(const FUniqueNetId & LocalUserId,FName SessionName,const FUniqueNetId & Friend)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 694–698

```
697 Возвращает false
```

<a id="sym-555333"></a>

## FOnlineSessionNull::SendSessionInviteToFriends

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 700 · function

```
bool FOnlineSessionNull::SendSessionInviteToFriends(int32 LocalUserNum,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 700–704

```
703 Возвращает false
```

<a id="sym-555334"></a>

## FOnlineSessionNull::SendSessionInviteToFriends

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 706 · function

```
bool FOnlineSessionNull::SendSessionInviteToFriends(const FUniqueNetId & LocalUserId,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 706–710

```
709 Возвращает false
```

<a id="sym-555335"></a>

## FOnlineSessionNull::JoinLANSession

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 712 · function

```
uint32 FOnlineSessionNull::JoinLANSession(int32 PlayerNum,FNamedOnlineSession * Session,const FOnlineSession * SearchSession)
```

AST · строки 712–731

```
714 Вызывает check(Session != nullptr)
716 Объявляет — uint32 Result = ONLINE_FAIL;
717 Записывает в Session->SessionState значение EOnlineSessionState::Pending
719 Если (Session->SessionInfo.IsValid() && SearchSession != nullptr && SearchSession->SessionInfo.IsValid())
722   Объявляет — const FOnlineSessionInfoNull* SearchSessionInfo = (const FOnlineSessionInfoNull*)SearchSession->SessionInfo.Get();
723   Объявляет — FOnlineSessionInfoNull* SessionInfo = (FOnlineSessionInfoNull*)Session->SessionInfo.Get();
724   Записывает в SessionInfo->SessionId значение SearchSessionInfo->SessionId
726   Записывает в SessionInfo->HostAddr значение SearchSessionInfo->HostAddr->Clone()
727   Записывает в Result значение ONLINE_SUCCESS
730 Возвращает Result
```

<a id="sym-555336"></a>

## FOnlineSessionNull::PingSearchResults

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 733 · function

```
bool FOnlineSessionNull::PingSearchResults(const FOnlineSessionSearchResult & SearchResult)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 733–736

```
735 Возвращает false
```

<a id="sym-555337"></a>

## GetConnectStringFromSessionInfo

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 739 · function

```
bool GetConnectStringFromSessionInfo(TSharedPtr<FOnlineSessionInfoNull> & SessionInfo,FString & ConnectInfo,int32 PortOverride=0)
```

AST · строки 739–760

```
741 Объявляет — bool bSuccess = false;
742 Если (SessionInfo.IsValid())
744   Если (SessionInfo->HostAddr.IsValid() && SessionInfo->HostAddr->IsValid())
746     Если (PortOverride != 0)
748       Записывает в ConnectInfo значение FString::Printf(TEXT("%s:%d"), *SessionInfo->HostAddr->ToString(false), PortOverride)
750     Иначе
752       Записывает в ConnectInfo значение FString::Printf(TEXT("%s"), *SessionInfo->HostAddr->ToString(true))
755     Записывает в bSuccess значение true
759 Возвращает bSuccess
```

<a id="sym-555338"></a>

## FOnlineSessionNull::GetResolvedConnectString

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 762 · function

```
bool FOnlineSessionNull::GetResolvedConnectString(FName SessionName,FString & ConnectInfo,FName PortType)
```

AST · строки 762–793

```
764 Объявляет — bool bSuccess = false;
766 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
767 Если (Session != NULL)
769   Объявляет — TSharedPtr<FOnlineSessionInfoNull> SessionInfo = StaticCastSharedPtr<FOnlineSessionInfoNull>(Session->SessionInfo);
770   Если (PortType == NAME_BeaconPort)
772     Объявляет — int32 BeaconListenPort = GetBeaconPortFromSessionSettings(Session->SessionSettings);
773     Записывает в bSuccess значение GetConnectStringFromSessionInfo(SessionInfo, ConnectInfo, BeaconListenPort)
775   Иначе
775     Если (PortType == NAME_GamePort)
777       Записывает в bSuccess значение GetConnectStringFromSessionInfo(SessionInfo, ConnectInfo)
780   Если (!bSuccess)
782     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Invalid session info for session %s in GetResolvedConnectString()"), *SessionName.ToString())
785 Иначе
787   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Unknown session name (%s) specified to GetResolvedConnectString()"), *SessionName.ToString())
792 Возвращает bSuccess
```

<a id="sym-555339"></a>

## FOnlineSessionNull::GetResolvedConnectString

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 795 · function

```
bool FOnlineSessionNull::GetResolvedConnectString(const FOnlineSessionSearchResult & SearchResult,FName PortType,FString & ConnectInfo)
```

AST · строки 795–820

```
797 Объявляет — bool bSuccess = false;
798 Если (SearchResult.Session.SessionInfo.IsValid())
800   Объявляет — TSharedPtr<FOnlineSessionInfoNull> SessionInfo = StaticCastSharedPtr<FOnlineSessionInfoNull>(SearchResult.Session.SessionInfo);
802   Если (PortType == NAME_BeaconPort)
804     Объявляет — int32 BeaconListenPort = GetBeaconPortFromSessionSettings(SearchResult.Session.SessionSettings);
805     Записывает в bSuccess значение GetConnectStringFromSessionInfo(SessionInfo, ConnectInfo, BeaconListenPort)
808   Иначе
808     Если (PortType == NAME_GamePort)
810       Записывает в bSuccess значение GetConnectStringFromSessionInfo(SessionInfo, ConnectInfo)
814 Если (!bSuccess || ConnectInfo.IsEmpty())
816   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Invalid session info in search result to GetResolvedConnectString()"))
819 Возвращает bSuccess
```

<a id="sym-555340"></a>

## FOnlineSessionNull::GetSessionSettings

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 822 · function

```
FOnlineSessionSettings * FOnlineSessionNull::GetSessionSettings(FName SessionName)
```

AST · строки 822–830

```
824 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
825 Если (Session)
827   Возвращает &Session->SessionSettings
829 Возвращает NULL
```

<a id="sym-555341"></a>

## FOnlineSessionNull::RegisterLocalPlayers

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 832 · function

```
void FOnlineSessionNull::RegisterLocalPlayers(FNamedOnlineSession * Session)
```

AST · строки 832–848

```
834 Ветка препроцессора — #if WITH_ENGINE
835   Если (!NullSubsystem->IsDedicated())
837     Объявляет — IOnlineVoicePtr VoiceInt = NullSubsystem->GetVoiceInterface();
838     Если (VoiceInt.IsValid())
840       Цикл — for (int32 Index = 0; Index < MAX_LOCAL_PLAYERS; Index++)
843         Вызывает VoiceInt->RegisterLocalTalker(Index)
```

<a id="sym-555342"></a>

## FOnlineSessionNull::RegisterVoice

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 850 · function

```
void FOnlineSessionNull::RegisterVoice(const FUniqueNetId & PlayerId)
```

AST · строки 850–867

```
852 Ветка препроцессора — #if WITH_ENGINE
853   Объявляет — IOnlineVoicePtr VoiceInt = NullSubsystem->GetVoiceInterface();
854   Если (VoiceInt.IsValid())
856     Если (!NullSubsystem->IsLocalPlayer(PlayerId))
858       Вызывает VoiceInt->RegisterRemoteTalker(PlayerId)
860     Иначе
863       Вызывает VoiceInt->ProcessMuteChangeNotification()
```

<a id="sym-555343"></a>

## FOnlineSessionNull::UnregisterVoice

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 869 · function

```
void FOnlineSessionNull::UnregisterVoice(const FUniqueNetId & PlayerId)
```

AST · строки 869–884

```
871 Ветка препроцессора — #if WITH_ENGINE
872   Объявляет — IOnlineVoicePtr VoiceInt = NullSubsystem->GetVoiceInterface();
873   Если (VoiceInt.IsValid())
875     Если (!NullSubsystem->IsLocalPlayer(PlayerId))
877       Если (VoiceInt.IsValid())
879         Вызывает VoiceInt->UnregisterRemoteTalker(PlayerId)
```

<a id="sym-555344"></a>

## FOnlineSessionNull::RegisterPlayer

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 886 · function

```
bool FOnlineSessionNull::RegisterPlayer(FName SessionName,const FUniqueNetId & PlayerId,bool bWasInvited)
```

AST · строки 886–891

```
888 Объявляет — TArray< FUniqueNetIdRef > Players;
889 Вызывает Players.Add(PlayerId.AsShared())
890 Возвращает RegisterPlayers(SessionName, Players, bWasInvited)
```

<a id="sym-555345"></a>

## FOnlineSessionNull::RegisterPlayers

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 893 · function

```
bool FOnlineSessionNull::RegisterPlayers(FName SessionName,const TArray<FUniqueNetIdRef> & Players,bool bWasInvited)
```

AST · строки 893–935

```
895 Объявляет — bool bSuccess = false;
896 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
897 Если (Session)
899   Записывает в bSuccess значение true
901   Цикл — for (int32 PlayerIdx=0; PlayerIdx<Players.Num(); PlayerIdx++)
903     Объявляет — const FUniqueNetIdRef& PlayerId = Players[PlayerIdx];
905     Объявляет — FUniqueNetIdMatcher PlayerMatch(*PlayerId);
906     Если (Session->RegisteredPlayers.IndexOfByPredicate(PlayerMatch) == INDEX_NONE)
908       Вызывает Session->RegisteredPlayers.Add(PlayerId)
909       Вызывает RegisterVoice(*PlayerId)
912       Если (Session->NumOpenPublicConnections > 0)
914         Операция — Session->NumOpenPublicConnections--
916       Иначе
916         Если (Session->NumOpenPrivateConnections > 0)
918           Операция — Session->NumOpenPrivateConnections--
921     Иначе
923       Вызывает RegisterVoice(*PlayerId)
924       Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("Player %s already registered in session %s"), *PlayerId->ToDebugString(), *SessionName.ToString())
928 Иначе
930   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("No game present to join for session (%s)"), *SessionName.ToString())
933 Вызывает TriggerOnRegisterPlayersCompleteDelegates(SessionName, Players, bSuccess)
934 Возвращает bSuccess
```

<a id="sym-555346"></a>

## FOnlineSessionNull::UnregisterPlayer

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 937 · function

```
bool FOnlineSessionNull::UnregisterPlayer(FName SessionName,const FUniqueNetId & PlayerId)
```

AST · строки 937–942

```
939 Объявляет — TArray< FUniqueNetIdRef > Players;
940 Вызывает Players.Add(PlayerId.AsShared())
941 Возвращает UnregisterPlayers(SessionName, Players)
```

<a id="sym-555347"></a>

## FOnlineSessionNull::UnregisterPlayers

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 944 · function

```
bool FOnlineSessionNull::UnregisterPlayers(FName SessionName,const TArray<FUniqueNetIdRef> & Players)
```

AST · строки 944–986

```
946 Объявляет — bool bSuccess = true;
948 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
949 Если (Session)
951   Цикл — for (int32 PlayerIdx=0; PlayerIdx < Players.Num(); PlayerIdx++)
953     Объявляет — const FUniqueNetIdRef& PlayerId = Players[PlayerIdx];
955     Объявляет — FUniqueNetIdMatcher PlayerMatch(*PlayerId);
956     Объявляет — int32 RegistrantIndex = Session->RegisteredPlayers.IndexOfByPredicate(PlayerMatch);
957     Если (RegistrantIndex != INDEX_NONE)
959       Вызывает Session->RegisteredPlayers.RemoveAtSwap(RegistrantIndex)
960       Вызывает UnregisterVoice(*PlayerId)
963       Если (Session->NumOpenPublicConnections < Session->SessionSettings.NumPublicConnections)
965         Операция — Session->NumOpenPublicConnections++
967       Иначе
967         Если (Session->NumOpenPrivateConnections < Session->SessionSettings.NumPrivateConnections)
969           Операция — Session->NumOpenPrivateConnections++
972     Иначе
974       Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Player %s is not part of session (%s)"), *PlayerId->ToDebugString(), *SessionName.ToString())
978 Иначе
980   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("No game present to leave for session (%s)"), *SessionName.ToString())
981   Записывает в bSuccess значение false
984 Вызывает TriggerOnUnregisterPlayersCompleteDelegates(SessionName, Players, bSuccess)
985 Возвращает bSuccess
```

<a id="sym-555348"></a>

## FOnlineSessionNull::Tick

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 988 · function

```
void FOnlineSessionNull::Tick(float DeltaTime)
```

AST · строки 988–992

```
990 Вызывает SCOPE_CYCLE_COUNTER(STAT_Session_Interface)
991 Вызывает TickLanTasks(DeltaTime)
```

<a id="sym-555349"></a>

## FOnlineSessionNull::TickLanTasks

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 994 · function

```
void FOnlineSessionNull::TickLanTasks(float DeltaTime)
```

Передаёт управление LANSessionManager.Tick с аргументами DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 994–997

```
996 Вызывает LANSessionManager.Tick(DeltaTime)
```

<a id="sym-555350"></a>

## FOnlineSessionNull::AppendSessionToPacket

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 999 · function

```
void FOnlineSessionNull::AppendSessionToPacket(FNboSerializeToBufferNull & Packet,FOnlineSession * Session)
```

AST · строки 999–1015

```
1002 Операция — ((FNboSerializeToBuffer&) Packet) << Session->OwningUserId->ToString() << Session->OwningUserName << Session->NumOpenPrivateConnections << Session->NumOpenPublicConnections
1008 Вызывает SetPortFromNetDriver(*NullSubsystem, Session->SessionInfo)
1011 Операция — Packet << *StaticCastSharedPtr<FOnlineSessionInfoNull>(Session->SessionInfo)
1014 Вызывает AppendSessionSettingsToPacket(Packet, &Session->SessionSettings)
```

<a id="sym-555351"></a>

## FOnlineSessionNull::AppendSessionSettingsToPacket

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 1017 · function

```
void FOnlineSessionNull::AppendSessionSettingsToPacket(FNboSerializeToBufferNull & Packet,FOnlineSessionSettings * SessionSettings)
```

AST · строки 1017–1063

```
1019 Ветка препроцессора — #if DEBUG_LAN_BEACON
1020   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Sending session settings to client"))
1024 Операция — ((FNboSerializeToBuffer&)Packet) << SessionSettings->NumPublicConnections << SessionSettings->NumPrivateConnections << (uint8)SessionSettings->bShouldAdvertise << (uint8)SessionSettings->bIsLANMatch << (uint8)SessionSettings->bIsDedicated << (uint8)SessionSettings->bUsesStats << (uint8)SessionSettings->bAllowJoinInProgress << (uint8)SessionSettings->bAllowInvites << (uint8)SessionSettings->bUsesPresence << (uint8)SessionSettings->bAllowJoinViaPresence << (uint8)SessionSettings->bAllowJoinViaPresenceFriendsOnly << (uint8)SessionSettings->bAntiCheatProtected << SessionSettings->BuildUniqueId
1039 Объявляет — int32 NumAdvertisedProperties = 0;
1040 Цикл — for (FSessionSettings::TConstIterator It(SessionSettings->Settings); It; ++It)
1042   Объявляет — const FOnlineSessionSetting& Setting = It.Value();
1043   Если (Setting.AdvertisementType >= EOnlineDataAdvertisementType::ViaOnlineService)
1045     Операция — NumAdvertisedProperties++
1050 Операция — ((FNboSerializeToBuffer&)Packet) << (int32)NumAdvertisedProperties
1051 Цикл — for (FSessionSettings::TConstIterator It(SessionSettings->Settings); It; ++It)
1053   Объявляет — const FOnlineSessionSetting& Setting = It.Value();
1054   Если (Setting.AdvertisementType >= EOnlineDataAdvertisementType::ViaOnlineService)
1056     Операция — ((FNboSerializeToBuffer&)Packet) << It.Key()
1057     Операция — Packet << Setting
1058     Ветка препроцессора — #if DEBUG_LAN_BEACON
1059       Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("%s"), *Setting.ToString())
```

<a id="sym-555352"></a>

## FOnlineSessionNull::OnValidQueryPacketReceived

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 1065 · function

```
void FOnlineSessionNull::OnValidQueryPacketReceived(uint8 * PacketData,int32 PacketLength,uint64 ClientNonce)
```

AST · строки 1065–1094

```
1068 Объявляет — UE::TScopeLock ScopeLock(SessionLock);
1069 Цикл — for (int32 SessionIndex = 0; SessionIndex < Sessions.Num(); SessionIndex++)
1071   Объявляет — FNamedOnlineSession* Session = &Sessions[SessionIndex];
1074   Если (Session && IsSessionJoinable(*Session))
1076     Объявляет — FNboSerializeToBufferNull Packet(LAN_BEACON_MAX_PACKET_SIZE);
1078     Вызывает LANSessionManager.CreateHostResponsePacket(Packet, ClientNonce)
1081     Вызывает AppendSessionToPacket(Packet, Session)
1084     Если (!Packet.HasOverflow())
1086       Вызывает LANSessionManager.BroadcastPacket(Packet, Packet.GetByteCount())
1088     Иначе
1090       Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("LAN broadcast packet overflow, cannot broadcast on LAN"))
```

<a id="sym-555353"></a>

## FOnlineSessionNull::ReadSessionFromPacket

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 1096 · function

```
void FOnlineSessionNull::ReadSessionFromPacket(FNboSerializeFromBufferNull & Packet,FOnlineSession * Session)
```

AST · строки 1096–1119

```
1098 Ветка препроцессора — #if DEBUG_LAN_BEACON
1099   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Reading session information from server"))
1103 Объявляет — FUniqueNetIdNullRef OwningUserId = FUniqueNetIdNull::Create();
1104 Операция — Packet >> const_cast<FUniqueNetIdNull&>(*OwningUserId) >> Session->OwningUserName >> Session->NumOpenPrivateConnections >> Session->NumOpenPublicConnections
1109 Записывает в Session->OwningUserId значение OwningUserId
1112 Объявляет — FOnlineSessionInfoNull* NullSessionInfo = new FOnlineSessionInfoNull();
1113 Записывает в NullSessionInfo->HostAddr значение ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->CreateInternetAddr()
1114 Операция — Packet >> *NullSessionInfo
1115 Записывает в Session->SessionInfo значение MakeShareable(NullSessionInfo)
1118 Вызывает ReadSettingsFromPacket(Packet, Session->SessionSettings)
```

<a id="sym-555354"></a>

## FOnlineSessionNull::ReadSettingsFromPacket

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 1121 · function

```
void FOnlineSessionNull::ReadSettingsFromPacket(FNboSerializeFromBufferNull & Packet,FOnlineSessionSettings & SessionSettings)
```

AST · строки 1121–1188

```
1123 Ветка препроцессора — #if DEBUG_LAN_BEACON
1124   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Reading game settings from server"))
1128 Вызывает SessionSettings.Settings.Empty()
1131 Операция — Packet >> SessionSettings.NumPublicConnections >> SessionSettings.NumPrivateConnections
1133 Объявляет — uint8 Read = 0;
1135 Операция — Packet >> Read
1136 Записывает в SessionSettings.bShouldAdvertise значение !!Read
1137 Операция — Packet >> Read
1138 Записывает в SessionSettings.bIsLANMatch значение !!Read
1139 Операция — Packet >> Read
1140 Записывает в SessionSettings.bIsDedicated значение !!Read
1141 Операция — Packet >> Read
1142 Записывает в SessionSettings.bUsesStats значение !!Read
1143 Операция — Packet >> Read
1144 Записывает в SessionSettings.bAllowJoinInProgress значение !!Read
1145 Операция — Packet >> Read
1146 Записывает в SessionSettings.bAllowInvites значение !!Read
1147 Операция — Packet >> Read
1148 Записывает в SessionSettings.bUsesPresence значение !!Read
1149 Операция — Packet >> Read
1150 Записывает в SessionSettings.bAllowJoinViaPresence значение !!Read
1151 Операция — Packet >> Read
1152 Записывает в SessionSettings.bAllowJoinViaPresenceFriendsOnly значение !!Read
1153 Операция — Packet >> Read
1154 Записывает в SessionSettings.bAntiCheatProtected значение !!Read
1157 Операция — Packet >> SessionSettings.BuildUniqueId
1160 Объявляет — int32 NumAdvertisedProperties = 0;
1162 Операция — Packet >> NumAdvertisedProperties
1163 Если (Packet.HasOverflow() == false)
1165   Объявляет — FName Key;
1167   Цикл — for (int32 Index = 0; Index < NumAdvertisedProperties && Packet.HasOverflow() == false; Index++)
1171     Объявляет — FOnlineSessionSetting Setting;
1172     Операция — Packet >> Key
1173     Операция — Packet >> Setting
1174     Вызывает SessionSettings.Set(Key, Setting)
1176     Ветка препроцессора — #if DEBUG_LAN_BEACON
1177       Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("%s"), *Setting->ToString())
1183 Если (Packet.HasOverflow())
1185   Вызывает SessionSettings.Settings.Empty()
1186   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Packet overflow detected in ReadGameSettingsFromPacket()"))
```

<a id="sym-555355"></a>

## FOnlineSessionNull::OnValidResponsePacketReceived

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 1190 · function

```
void FOnlineSessionNull::OnValidResponsePacketReceived(uint8 * PacketData,int32 PacketLength)
```

AST · строки 1190–1239

```
1192 Если (CurrentSessionSearch.IsValid())
1194   Объявляет — FOnlineSessionSearchResult SearchResult;
1197   Записывает в SearchResult.PingInMs значение static_cast<int32>((FPlatformTime::Seconds() - SessionSearchStartInSeconds) * 1000)
1200   Объявляет — FNboSerializeFromBufferNull Packet(PacketData, PacketLength);
1202   Вызывает ReadSessionFromPacket(Packet, &SearchResult.Session)
1204   Объявляет — const int32 BuildUniqueId = GetBuildUniqueId();
1206   Если (SearchResult.Session.SessionSettings.BuildUniqueId == BuildUniqueId)
1210     Объявляет — const FString& NewSessionId = SearchResult.Session.GetSessionIdStr();
1211     Объявляет — bool bAlreadyInResults = false;
1212     Перебор — for (const FOnlineSessionSearchResult& Existing : CurrentSessionSearch->SearchResults)
1214       Если (Existing.Session.GetSessionIdStr() == NewSessionId)
1216         Записывает в bAlreadyInResults значение true
1217         Выходит из ближайшего цикла или switch — break;
1221     Если (!bAlreadyInResults)
1223       Вызывает CurrentSessionSearch->SearchResults.Emplace(MoveTemp(SearchResult))
1226   Иначе
1228     Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Rejecting search result [%s]: mismatched build id. Local: %d - Session: %d"), *SearchResult.Session.GetSessionIdStr(), BuildUniqueId, SearchResult.Session.SessionSettings.BuildUniqueId)
1235 Иначе
1237   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Failed to create new online game settings object"))
```

<a id="sym-555356"></a>

## FOnlineSessionNull::FinalizeLANSearch

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 1241 · function

```
uint32 FOnlineSessionNull::FinalizeLANSearch()
```

AST · строки 1241–1249

```
1243 Если (LANSessionManager.GetBeaconState() == ELanBeaconState::Searching)
1245   Вызывает LANSessionManager.StopLANSession()
1248 Возвращает UpdateLANStatus()
```

<a id="sym-555357"></a>

## FOnlineSessionNull::OnLANSearchTimeout

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 1251 · function

```
void FOnlineSessionNull::OnLANSearchTimeout()
```

AST · строки 1251–1269

```
1253 Вызывает FinalizeLANSearch()
1255 Если (CurrentSessionSearch.IsValid())
1257   Если (CurrentSessionSearch->SearchResults.Num() > 0)
1260     Вызывает CurrentSessionSearch->SortSearchResults()
1262   Записывает в CurrentSessionSearch->SearchState значение EOnlineAsyncTaskState::Done
1264   Записывает в CurrentSessionSearch значение NULL
1268 Вызывает TriggerOnFindSessionsCompleteDelegates(true)
```

<a id="sym-555358"></a>

## FOnlineSessionNull::GetNumSessions

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 1271 · function

```
int32 FOnlineSessionNull::GetNumSessions()
```

AST · строки 1271–1275

```
1273 Объявляет — UE::TScopeLock ScopeLock(SessionLock);
1274 Возвращает Sessions.Num()
```

<a id="sym-555359"></a>

## FOnlineSessionNull::DumpSessionState

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 1277 · function

```
void FOnlineSessionNull::DumpSessionState()
```

AST · строки 1277–1285

```
1279 Объявляет — UE::TScopeLock ScopeLock(SessionLock);
1281 Цикл — for (int32 SessionIdx=0; SessionIdx < Sessions.Num(); SessionIdx++)
1283   Вызывает DumpNamedSession(&Sessions[SessionIdx])
```

<a id="sym-555360"></a>

## FOnlineSessionNull::RegisterLocalPlayer

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 1287 · function

```
void FOnlineSessionNull::RegisterLocalPlayer(const FUniqueNetId & PlayerId,FName SessionName,const FOnRegisterLocalPlayerCompleteDelegate & Delegate)
```

Передаёт управление Delegate.ExecuteIfBound с аргументами PlayerId, EOnJoinSessionCompleteResult::Success. Сам вызов записан как отдельная инструкция.

AST · строки 1287–1290

```
1289 Вызывает Delegate.ExecuteIfBound(PlayerId, EOnJoinSessionCompleteResult::Success)
```

<a id="sym-555361"></a>

## FOnlineSessionNull::UnregisterLocalPlayer

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 1292 · function

```
void FOnlineSessionNull::UnregisterLocalPlayer(const FUniqueNetId & PlayerId,FName SessionName,const FOnUnregisterLocalPlayerCompleteDelegate & Delegate)
```

Передаёт управление Delegate.ExecuteIfBound с аргументами PlayerId, true. Сам вызов записан как отдельная инструкция.

AST · строки 1292–1295

```
1294 Вызывает Delegate.ExecuteIfBound(PlayerId, true)
```

<a id="sym-555362"></a>

## FOnlineSessionNull::SetPortFromNetDriver

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 1297 · function

```
void FOnlineSessionNull::SetPortFromNetDriver(const FOnlineSubsystemNull & Subsystem,const TSharedPtr<FOnlineSessionInfo> & SessionInfo)
```

AST · строки 1297–1307

```
1299 Ветка препроцессора — #if WITH_ENGINE
1300   Объявляет — auto NetDriverPort = GetPortFromNetDriver(Subsystem.GetInstanceName());
1301   Объявляет — auto SessionInfoNull = StaticCastSharedPtr<FOnlineSessionInfoNull>(SessionInfo);
1302   Если (SessionInfoNull.IsValid() && SessionInfoNull->HostAddr.IsValid())
1304     Вызывает SessionInfoNull->HostAddr->SetPort(NetDriverPort)
```

<a id="sym-555363"></a>

## FOnlineSessionNull::IsHost

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 1309 · function

```
bool FOnlineSessionNull::IsHost(const FNamedOnlineSession & Session) const
```

AST · строки 1309–1324

```
1311 Если (NullSubsystem->IsDedicated())
1313   Возвращает true
1316 Объявляет — IOnlineIdentityPtr IdentityInt = NullSubsystem->GetIdentityInterface();
1317 Если (!IdentityInt.IsValid())
1319   Возвращает false
1322 Объявляет — FUniqueNetIdPtr UserId = IdentityInt->GetUniquePlayerId(Session.HostingPlayerNum);
1323 Возвращает (UserId.IsValid() && (*UserId == *Session.OwningUserId))
```

<a id="sym-555364"></a>

## FOnlineSessionNull::CreateSessionIdFromString

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.cpp, строка 1326 · function

```
FUniqueNetIdPtr FOnlineSessionNull::CreateSessionIdFromString(const FString & SessionIdStr)
```

AST · строки 1326–1334

```
1328 Объявляет — FUniqueNetIdPtr SessionId;
1329 Если (!SessionIdStr.IsEmpty())
1331   Записывает в SessionId значение FUniqueNetIdNull::Create(SessionIdStr)
1333 Возвращает SessionId
```

<a id="sym-555365"></a>

## FOnlineSessionNull::FOnlineSessionNull

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 29 · function

```
FOnlineSessionNull::FOnlineSessionNull()
```

AST · строки 29–32

```
29 Инициализирует — : NullSubsystem(NULL), CurrentSessionSearch(NULL)
32 Пустое тело функции.
```

<a id="sym-555366"></a>

## FOnlineSessionNull::TickLanTasks

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 39 · prototype

```
void FOnlineSessionNull::TickLanTasks(float DeltaTime)
```

[Разбор связанной реализации](symbols-0556.md#sym-555349)

Комментарий исходника

```
Ticks any lan beacon background tasks

@param DeltaTime the time since the last tick
```

<a id="sym-555367"></a>

## FOnlineSessionNull::NeedsToAdvertise

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 46 · prototype

```
bool FOnlineSessionNull::NeedsToAdvertise()
```

[Разбор связанной реализации](symbols-0556.md#sym-555309)

Комментарий исходника

```
Checks whether there are any sessions that need to be advertised (over LAN)

@return true if there is at least one
```

<a id="sym-555368"></a>

## FOnlineSessionNull::NeedsToAdvertise

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 53 · prototype

```
bool FOnlineSessionNull::NeedsToAdvertise(FNamedOnlineSession & Session)
```

[Разбор связанной реализации](symbols-0556.md#sym-555310)

Комментарий исходника

```
Determines whether this particular session should be advertised (over LAN)

@return true if yes
```

<a id="sym-555369"></a>

## FOnlineSessionNull::IsSessionJoinable

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 60 · prototype

```
bool FOnlineSessionNull::IsSessionJoinable(const FNamedOnlineSession & Session) const
```

[Разбор связанной реализации](symbols-0556.md#sym-555311)

Комментарий исходника

```
Determines whether this particular session is joinable.

@return true if yes
```

<a id="sym-555370"></a>

## FOnlineSessionNull::UpdateLANStatus

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 67 · prototype

```
uint32 FOnlineSessionNull::UpdateLANStatus()
```

[Разбор связанной реализации](symbols-0556.md#sym-555312)

Комментарий исходника

```
Updates the status of LAN session (creates it if needed, shuts down if not)

@return ONLINE_SUCCESS if everything went successful, an error code otherwise
```

<a id="sym-555371"></a>

## FOnlineSessionNull::JoinLANSession

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 78 · prototype

```
uint32 FOnlineSessionNull::JoinLANSession(int32 PlayerNum,class FNamedOnlineSession * Session,const class FOnlineSession * SearchSession)
```

[Разбор связанной реализации](symbols-0556.md#sym-555335)

Комментарий исходника

```
Join a LAN session

@param PlayerNum local index of the user initiating the request
@param Session newly allocated session with join information
@param SearchSession the desired session to join

@return ONLINE_SUCCESS if successful, an error code otherwise
```

<a id="sym-555372"></a>

## FOnlineSessionNull::FindLANSession

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 85 · prototype

```
uint32 FOnlineSessionNull::FindLANSession()
```

[Разбор связанной реализации](symbols-0556.md#sym-555324)

Комментарий исходника

```
Builds a LAN search query and broadcasts it

@return ONLINE_SUCCESS if successful, an error code otherwise
```

<a id="sym-555373"></a>

## FOnlineSessionNull::FinalizeLANSearch

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 92 · prototype

```
uint32 FOnlineSessionNull::FinalizeLANSearch()
```

[Разбор связанной реализации](symbols-0556.md#sym-555356)

Комментарий исходника

```
Finishes searching over LAN and returns to hosting (if needed)

@return ONLINE_SUCCESS if successful, an error code otherwise
```

<a id="sym-555374"></a>

## FOnlineSessionNull::AppendSessionToPacket

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 101 · prototype

```
void FOnlineSessionNull::AppendSessionToPacket(class FNboSerializeToBufferNull & Packet,class FOnlineSession * Session)
```

[Разбор связанной реализации](symbols-0556.md#sym-555350)

Комментарий исходника

```
Adds the game session data to the packet that is sent by the host
in response to a server query

@param Packet the writer object that will encode the data
@param Session the session to add to the packet
```

<a id="sym-555375"></a>

## FOnlineSessionNull::AppendSessionSettingsToPacket

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 110 · prototype

```
void FOnlineSessionNull::AppendSessionSettingsToPacket(class FNboSerializeToBufferNull & Packet,FOnlineSessionSettings * SessionSettings)
```

[Разбор связанной реализации](symbols-0556.md#sym-555351)

Комментарий исходника

```
Adds the game settings data to the packet that is sent by the host
in response to a server query

@param Packet the writer object that will encode the data
@param SessionSettings the session settings to add to the packet
```

<a id="sym-555376"></a>

## FOnlineSessionNull::ReadSessionFromPacket

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 119 · prototype

```
void FOnlineSessionNull::ReadSessionFromPacket(class FNboSerializeFromBufferNull & Packet,class FOnlineSession * Session)
```

[Разбор связанной реализации](symbols-0556.md#sym-555353)

Комментарий исходника

```
Reads the settings data from the packet and applies it to the
specified object

@param Packet the reader object that will read the data
@param SessionSettings the session settings to copy the data to
```

<a id="sym-555377"></a>

## FOnlineSessionNull::ReadSettingsFromPacket

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 128 · prototype

```
void FOnlineSessionNull::ReadSettingsFromPacket(class FNboSerializeFromBufferNull & Packet,FOnlineSessionSettings & SessionSettings)
```

[Разбор связанной реализации](symbols-0556.md#sym-555354)

Комментарий исходника

```
Reads the settings data from the packet and applies it to the
specified object

@param Packet the reader object that will read the data
@param SessionSettings the session settings to copy the data to
```

<a id="sym-555378"></a>

## FOnlineSessionNull::OnValidQueryPacketReceived

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 137 · prototype

```
void FOnlineSessionNull::OnValidQueryPacketReceived(uint8 * PacketData,int32 PacketLength,uint64 ClientNonce)
```

[Разбор связанной реализации](symbols-0556.md#sym-555352)

Комментарий исходника

```
Delegate triggered when the LAN beacon has detected a valid client request has been received

@param PacketData packet data sent by the requesting client with header information removed
@param PacketLength length of the packet not including header size
@param ClientNonce the nonce returned by the client to return with the server packet
```

<a id="sym-555379"></a>

## FOnlineSessionNull::OnValidResponsePacketReceived

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 145 · prototype

```
void FOnlineSessionNull::OnValidResponsePacketReceived(uint8 * PacketData,int32 PacketLength)
```

[Разбор связанной реализации](symbols-0556.md#sym-555355)

Комментарий исходника

```
Delegate triggered when the LAN beacon has detected a valid host response to a client request has been received

@param PacketData packet data sent by the requesting client with header information removed
@param PacketLength length of the packet not including header size
```

<a id="sym-555380"></a>

## FOnlineSessionNull::OnLANSearchTimeout

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 150 · prototype

```
void FOnlineSessionNull::OnLANSearchTimeout()
```

[Разбор связанной реализации](symbols-0556.md#sym-555357)

Комментарий исходника

```
Delegate triggered when the LAN beacon has finished searching (some time after last received host packet)
```

<a id="sym-555381"></a>

## FOnlineSessionNull::SetPortFromNetDriver

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 155 · prototype

```
void FOnlineSessionNull::SetPortFromNetDriver(const FOnlineSubsystemNull & Subsystem,const TSharedPtr<FOnlineSessionInfo> & SessionInfo)
```

[Разбор связанной реализации](symbols-0556.md#sym-555362)

Комментарий исходника

```
Attempt to set the host port in the session info based on the actual port the netdriver is using.
```

<a id="sym-555382"></a>

## FOnlineSessionNull::IsHost

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 160 · prototype

```
bool FOnlineSessionNull::IsHost(const FNamedOnlineSession & Session) const
```

[Разбор связанной реализации](symbols-0556.md#sym-555363)

Комментарий исходника

```
Returns true if the session owner is also the host.
```

<a id="sym-555383"></a>

## FOnlineSessionNull::FOnlineSessionNull

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 176 · function

```
FOnlineSessionNull::FOnlineSessionNull(class FOnlineSubsystemNull * InSubsystem)
```

AST · строки 176–180

```
176 Инициализирует — : NullSubsystem(InSubsystem), CurrentSessionSearch(NULL), SessionSearchStartInSeconds(0)
180 Пустое тело функции.
```

<a id="sym-555384"></a>

## FOnlineSessionNull::Tick

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 185 · prototype

```
void FOnlineSessionNull::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0556.md#sym-555348)

Комментарий исходника

```
Session tick for various background tasks
```

<a id="sym-555385"></a>

## FOnlineSessionNull::AddNamedSession

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 188 · function

```
class:FNamedOnlineSession * FOnlineSessionNull::AddNamedSession(FName SessionName,const FOnlineSessionSettings & SessionSettings)
```

AST · строки 188–192

```
190 Объявляет — UE::TScopeLock ScopeLock(SessionLock);
191 Возвращает &Sessions.Emplace_GetRef(SessionName, SessionSettings)
```

<a id="sym-555386"></a>

## FOnlineSessionNull::AddNamedSession

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 194 · function

```
class:FNamedOnlineSession * FOnlineSessionNull::AddNamedSession(FName SessionName,const FOnlineSession & Session)
```

AST · строки 194–198

```
196 Объявляет — UE::TScopeLock ScopeLock(SessionLock);
197 Возвращает &Sessions.Emplace_GetRef(SessionName, Session)
```

<a id="sym-555387"></a>

## FOnlineSessionNull::CheckPendingSessionInvite

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 203 · prototype

```
void FOnlineSessionNull::CheckPendingSessionInvite()
```

Комментарий исходника

```
Parse the command line for invite/join information at launch
```

<a id="sym-555388"></a>

## FOnlineSessionNull::RegisterVoice

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 210 · prototype

```
void FOnlineSessionNull::RegisterVoice(const FUniqueNetId & PlayerId)
```

[Разбор связанной реализации](symbols-0556.md#sym-555342)

Комментарий исходника

```
Registers and updates voice data for the given player id

@param PlayerId player to register with the voice subsystem
```

<a id="sym-555389"></a>

## FOnlineSessionNull::UnregisterVoice

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 217 · prototype

```
void FOnlineSessionNull::UnregisterVoice(const FUniqueNetId & PlayerId)
```

[Разбор связанной реализации](symbols-0556.md#sym-555343)

Комментарий исходника

```
Unregisters a given player id from the voice subsystem

@param PlayerId player to unregister with the voice subsystem
```

<a id="sym-555390"></a>

## FOnlineSessionNull::RegisterLocalPlayers

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 224 · prototype

```
void FOnlineSessionNull::RegisterLocalPlayers(class FNamedOnlineSession * Session)
```

[Разбор связанной реализации](symbols-0556.md#sym-555341)

Комментарий исходника

```
Registers all local players with the current session

@param Session the session that they are registering in
```

<a id="sym-555391"></a>

## FOnlineSessionNull::~FOnlineSessionNull

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 228 · prototype

```
FOnlineSessionNull::~FOnlineSessionNull()
```

Явное объявление · строки 228–228

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-555392"></a>

## FOnlineSessionNull::CreateSessionIdFromString

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 230 · prototype

```
FUniqueNetIdPtr FOnlineSessionNull::CreateSessionIdFromString(const FString & SessionIdStr)
```

[Разбор связанной реализации](symbols-0556.md#sym-555364)

<a id="sym-555393"></a>

## FOnlineSessionNull::GetNamedSession

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 232 · function

```
FNamedOnlineSession * FOnlineSessionNull::GetNamedSession(FName SessionName)
```

AST · строки 232–243

```
234 Объявляет — UE::TScopeLock ScopeLock(SessionLock);
235 Цикл — for (int32 SearchIndex = 0; SearchIndex < Sessions.Num(); SearchIndex++)
237   Если (Sessions[SearchIndex].SessionName == SessionName)
239     Возвращает &Sessions[SearchIndex]
242 Возвращает NULL
```

<a id="sym-555394"></a>

## FOnlineSessionNull::RemoveNamedSession

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 245 · function

```
void FOnlineSessionNull::RemoveNamedSession(FName SessionName)
```

AST · строки 245–256

```
247 Объявляет — UE::TScopeLock ScopeLock(SessionLock);
248 Цикл — for (int32 SearchIndex = 0; SearchIndex < Sessions.Num(); SearchIndex++)
250   Если (Sessions[SearchIndex].SessionName == SessionName)
252     Вызывает Sessions.RemoveAtSwap(SearchIndex)
253     Завершает вызов без значения
```

<a id="sym-555395"></a>

## FOnlineSessionNull::GetSessionState

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 258 · function

```
EOnlineSessionState::Type FOnlineSessionNull::GetSessionState(FName SessionName) const
```

AST · строки 258–270

```
260 Объявляет — UE::TScopeLock ScopeLock(SessionLock);
261 Цикл — for (int32 SearchIndex = 0; SearchIndex < Sessions.Num(); SearchIndex++)
263   Если (Sessions[SearchIndex].SessionName == SessionName)
265     Возвращает Sessions[SearchIndex].SessionState
269 Возвращает EOnlineSessionState::NoSession
```

<a id="sym-555396"></a>

## FOnlineSessionNull::HasPresenceSession

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 272 · function

```
bool FOnlineSessionNull::HasPresenceSession()
```

AST · строки 272–284

```
274 Объявляет — UE::TScopeLock ScopeLock(SessionLock);
275 Цикл — for (int32 SearchIndex = 0; SearchIndex < Sessions.Num(); SearchIndex++)
277   Если (Sessions[SearchIndex].SessionSettings.bUsesPresence)
279     Возвращает true
283 Возвращает false
```

<a id="sym-555397"></a>

## FOnlineSessionNull::CreateSession

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 287 · prototype

```
bool FOnlineSessionNull::CreateSession(int32 HostingPlayerNum,FName SessionName,const FOnlineSessionSettings & NewSessionSettings)
```

[Разбор связанной реализации](symbols-0556.md#sym-555307)

Комментарий исходника

```
IOnlineSession
```

<a id="sym-555398"></a>

## FOnlineSessionNull::CreateSession

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 288 · prototype

```
bool FOnlineSessionNull::CreateSession(const FUniqueNetId & HostingPlayerId,FName SessionName,const FOnlineSessionSettings & NewSessionSettings)
```

[Разбор связанной реализации](symbols-0556.md#sym-555308)

<a id="sym-555399"></a>

## FOnlineSessionNull::StartSession

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 289 · prototype

```
bool FOnlineSessionNull::StartSession(FName SessionName)
```

[Разбор связанной реализации](symbols-0556.md#sym-555313)

<a id="sym-555400"></a>

## FOnlineSessionNull::UpdateSession

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 290 · prototype

```
bool FOnlineSessionNull::UpdateSession(FName SessionName,FOnlineSessionSettings & UpdatedSessionSettings,bool bShouldRefreshOnlineData=true)
```

[Разбор связанной реализации](symbols-0556.md#sym-555314)

<a id="sym-555401"></a>

## FOnlineSessionNull::EndSession

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 291 · prototype

```
bool FOnlineSessionNull::EndSession(FName SessionName)
```

[Разбор связанной реализации](symbols-0556.md#sym-555315)

<a id="sym-555402"></a>

## FOnlineSessionNull::DestroySession

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 292 · prototype

```
bool FOnlineSessionNull::DestroySession(FName SessionName,const FOnDestroySessionCompleteDelegate & CompletionDelegate=FOnDestroySessionCompleteDelegate ())
```

[Разбор связанной реализации](symbols-0556.md#sym-555316)

<a id="sym-555403"></a>

## FOnlineSessionNull::IsPlayerInSession

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 293 · prototype

```
bool FOnlineSessionNull::IsPlayerInSession(FName SessionName,const FUniqueNetId & UniqueId)
```

[Разбор связанной реализации](symbols-0556.md#sym-555317)

<a id="sym-555404"></a>

## FOnlineSessionNull::StartMatchmaking

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 294 · prototype

```
bool FOnlineSessionNull::StartMatchmaking(const TArray<FUniqueNetIdRef> & LocalPlayers,FName SessionName,const FOnlineSessionSettings & NewSessionSettings,TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

[Разбор связанной реализации](symbols-0556.md#sym-555318)

<a id="sym-555405"></a>

## FOnlineSessionNull::CancelMatchmaking

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 295 · prototype

```
bool FOnlineSessionNull::CancelMatchmaking(int32 SearchingPlayerNum,FName SessionName)
```

[Разбор связанной реализации](symbols-0556.md#sym-555319)

<a id="sym-555406"></a>

## FOnlineSessionNull::CancelMatchmaking

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 296 · prototype

```
bool FOnlineSessionNull::CancelMatchmaking(const FUniqueNetId & SearchingPlayerId,FName SessionName)
```

[Разбор связанной реализации](symbols-0556.md#sym-555320)

<a id="sym-555407"></a>

## FOnlineSessionNull::FindSessions

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 297 · prototype

```
bool FOnlineSessionNull::FindSessions(int32 SearchingPlayerNum,const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

[Разбор связанной реализации](symbols-0556.md#sym-555321)

<a id="sym-555408"></a>

## FOnlineSessionNull::FindSessions

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 298 · prototype

```
bool FOnlineSessionNull::FindSessions(const FUniqueNetId & SearchingPlayerId,const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

[Разбор связанной реализации](symbols-0556.md#sym-555322)

<a id="sym-555409"></a>

## FOnlineSessionNull::FindSessionById

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 299 · prototype

```
bool FOnlineSessionNull::FindSessionById(const FUniqueNetId & SearchingUserId,const FUniqueNetId & SessionId,const FUniqueNetId & FriendId,const FOnSingleSessionResultCompleteDelegate & CompletionDelegate)
```

[Разбор связанной реализации](symbols-0556.md#sym-555323)

<a id="sym-555410"></a>

## FOnlineSessionNull::CancelFindSessions

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 300 · prototype

```
bool FOnlineSessionNull::CancelFindSessions()
```

[Разбор связанной реализации](symbols-0556.md#sym-555325)

<a id="sym-555411"></a>

## FOnlineSessionNull::PingSearchResults

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 301 · prototype

```
bool FOnlineSessionNull::PingSearchResults(const FOnlineSessionSearchResult & SearchResult)
```

[Разбор связанной реализации](symbols-0556.md#sym-555336)

<a id="sym-555412"></a>

## FOnlineSessionNull::JoinSession

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 302 · prototype

```
bool FOnlineSessionNull::JoinSession(int32 PlayerNum,FName SessionName,const FOnlineSessionSearchResult & DesiredSession)
```

[Разбор связанной реализации](symbols-0556.md#sym-555326)

<a id="sym-555413"></a>

## FOnlineSessionNull::JoinSession

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 303 · prototype

```
bool FOnlineSessionNull::JoinSession(const FUniqueNetId & PlayerId,FName SessionName,const FOnlineSessionSearchResult & DesiredSession)
```

[Разбор связанной реализации](symbols-0556.md#sym-555327)

<a id="sym-555414"></a>

## FOnlineSessionNull::FindFriendSession

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 304 · prototype

```
bool FOnlineSessionNull::FindFriendSession(int32 LocalUserNum,const FUniqueNetId & Friend)
```

[Разбор связанной реализации](symbols-0556.md#sym-555328)

<a id="sym-555415"></a>

## FOnlineSessionNull::FindFriendSession

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 305 · prototype

```
bool FOnlineSessionNull::FindFriendSession(const FUniqueNetId & LocalUserId,const FUniqueNetId & Friend)
```

[Разбор связанной реализации](symbols-0556.md#sym-555329)

<a id="sym-555416"></a>

## FOnlineSessionNull::FindFriendSession

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 306 · prototype

```
bool FOnlineSessionNull::FindFriendSession(const FUniqueNetId & LocalUserId,const TArray<FUniqueNetIdRef> & FriendList)
```

[Разбор связанной реализации](symbols-0556.md#sym-555330)

<a id="sym-555417"></a>

## FOnlineSessionNull::SendSessionInviteToFriend

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 307 · prototype

```
bool FOnlineSessionNull::SendSessionInviteToFriend(int32 LocalUserNum,FName SessionName,const FUniqueNetId & Friend)
```

[Разбор связанной реализации](symbols-0556.md#sym-555331)

<a id="sym-555418"></a>

## FOnlineSessionNull::SendSessionInviteToFriend

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 308 · prototype

```
bool FOnlineSessionNull::SendSessionInviteToFriend(const FUniqueNetId & LocalUserId,FName SessionName,const FUniqueNetId & Friend)
```

[Разбор связанной реализации](symbols-0556.md#sym-555332)

<a id="sym-555419"></a>

## FOnlineSessionNull::SendSessionInviteToFriends

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 309 · prototype

```
bool FOnlineSessionNull::SendSessionInviteToFriends(int32 LocalUserNum,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

[Разбор связанной реализации](symbols-0556.md#sym-555333)

<a id="sym-555420"></a>

## FOnlineSessionNull::SendSessionInviteToFriends

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 310 · prototype

```
bool FOnlineSessionNull::SendSessionInviteToFriends(const FUniqueNetId & LocalUserId,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

[Разбор связанной реализации](symbols-0556.md#sym-555334)

<a id="sym-555421"></a>

## FOnlineSessionNull::GetResolvedConnectString

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 311 · prototype

```
bool FOnlineSessionNull::GetResolvedConnectString(FName SessionName,FString & ConnectInfo,FName PortType)
```

[Разбор связанной реализации](symbols-0556.md#sym-555338)

<a id="sym-555422"></a>

## FOnlineSessionNull::GetResolvedConnectString

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 312 · prototype

```
bool FOnlineSessionNull::GetResolvedConnectString(const FOnlineSessionSearchResult & SearchResult,FName PortType,FString & ConnectInfo)
```

[Разбор связанной реализации](symbols-0556.md#sym-555339)

<a id="sym-555423"></a>

## FOnlineSessionNull::GetSessionSettings

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 313 · prototype

```
FOnlineSessionSettings * FOnlineSessionNull::GetSessionSettings(FName SessionName)
```

[Разбор связанной реализации](symbols-0556.md#sym-555340)

<a id="sym-555424"></a>

## FOnlineSessionNull::RegisterPlayer

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 314 · prototype

```
bool FOnlineSessionNull::RegisterPlayer(FName SessionName,const FUniqueNetId & PlayerId,bool bWasInvited)
```

[Разбор связанной реализации](symbols-0556.md#sym-555344)

<a id="sym-555425"></a>

## FOnlineSessionNull::RegisterPlayers

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 315 · prototype

```
bool FOnlineSessionNull::RegisterPlayers(FName SessionName,const TArray<FUniqueNetIdRef> & Players,bool bWasInvited=false)
```

[Разбор связанной реализации](symbols-0556.md#sym-555345)

<a id="sym-555426"></a>

## FOnlineSessionNull::UnregisterPlayer

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 316 · prototype

```
bool FOnlineSessionNull::UnregisterPlayer(FName SessionName,const FUniqueNetId & PlayerId)
```

[Разбор связанной реализации](symbols-0556.md#sym-555346)

<a id="sym-555427"></a>

## FOnlineSessionNull::UnregisterPlayers

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 317 · prototype

```
bool FOnlineSessionNull::UnregisterPlayers(FName SessionName,const TArray<FUniqueNetIdRef> & Players)
```

[Разбор связанной реализации](symbols-0556.md#sym-555347)

<a id="sym-555428"></a>

## FOnlineSessionNull::RegisterLocalPlayer

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 318 · prototype

```
void FOnlineSessionNull::RegisterLocalPlayer(const FUniqueNetId & PlayerId,FName SessionName,const FOnRegisterLocalPlayerCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0556.md#sym-555360)

<a id="sym-555429"></a>

## FOnlineSessionNull::UnregisterLocalPlayer

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 319 · prototype

```
void FOnlineSessionNull::UnregisterLocalPlayer(const FUniqueNetId & PlayerId,FName SessionName,const FOnUnregisterLocalPlayerCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0556.md#sym-555361)

<a id="sym-555430"></a>

## FOnlineSessionNull::GetNumSessions

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 320 · prototype

```
int32 FOnlineSessionNull::GetNumSessions()
```

[Разбор связанной реализации](symbols-0556.md#sym-555358)

<a id="sym-555431"></a>

## FOnlineSessionNull::DumpSessionState

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSessionInterfaceNull.h, строка 321 · prototype

```
void FOnlineSessionNull::DumpSessionState()
```

[Разбор связанной реализации](symbols-0556.md#sym-555359)

<a id="sym-555432"></a>

## FOnlineStoreV2Null::FOnlineStoreV2Null

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineStoreV2InterfaceNull.cpp, строка 8 · function

```
FOnlineStoreV2Null::FOnlineStoreV2Null(FOnlineSubsystemNull & InNullSubsystem)
```

AST · строки 8–16

```
9 Инициализирует — : NullSubsystem(InNullSubsystem)
11 Вызывает CreateFakeOffer(TEXT("Item1_Id"), TEXT("Cool Item1"), TEXT("Super cool Item1"), 3)
12 Вызывает CreateFakeOffer(TEXT("Item2_Id"), TEXT("Nice Item2"), TEXT("Very nice Item2"), 40)
13 Вызывает CreateFakeOffer(TEXT("Item3_Id"), TEXT("Fab Item3"), TEXT("Faboulous Item3"), 500)
14 Вызывает CreateFakeOffer(TEXT("Item4_Id"), TEXT("$$$ Item4"), TEXT("Expensive Item4"), 6000)
15 Вызывает CreateFakeOffer(TEXT("Item5_Id"), TEXT("Fake Item5"), TEXT("Sooo fake Item5"), 70000)
```

<a id="sym-555433"></a>

## FOnlineStoreV2Null::QueryCategories

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineStoreV2InterfaceNull.cpp, строка 18 · function

```
void FOnlineStoreV2Null::QueryCategories(const FUniqueNetId & UserId,const FOnQueryOnlineStoreCategoriesComplete & Delegate)
```

AST · строки 18–24

```
20 Вызывает NullSubsystem.ExecuteNextTick([Delegate]() { Delegate.ExecuteIfBound(false, TEXT("FOnlineStoreV2Null::QueryCategories Not Implemented")); })
```

<a id="sym-555434"></a>

## FOnlineStoreV2Null::QueryCategories::__anon2f09f0090102

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineStoreV2InterfaceNull.cpp, строка 21 · function

```
FOnlineStoreV2Null::QueryCategories::__anon2f09f0090102()
```

Лямбда AST · строки 21–23

```
20 Захват лямбды — [Delegate]
22 Вызывает Delegate.ExecuteIfBound(false, TEXT("FOnlineStoreV2Null::QueryCategories Not Implemented"))
```

<a id="sym-555435"></a>

## FOnlineStoreV2Null::GetCategories

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineStoreV2InterfaceNull.cpp, строка 26 · function

```
void FOnlineStoreV2Null::GetCategories(TArray<FOnlineStoreCategory> & OutCategories) const
```

Передаёт управление OutCategories.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает OutCategories.Empty()
```

<a id="sym-555436"></a>

## FOnlineStoreV2Null::QueryOffersByFilter

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineStoreV2InterfaceNull.cpp, строка 31 · function

```
void FOnlineStoreV2Null::QueryOffersByFilter(const FUniqueNetId & UserId,const FOnlineStoreFilter & Filter,const FOnQueryOnlineStoreOffersComplete & Delegate)
```

AST · строки 31–44

```
33 Если (!UserId.IsValid())
35   Вызывает NullSubsystem.ExecuteNextTick([Delegate]() { const bool bWasSuccessful = false; Delegate.ExecuteIfBound(bWasSuccessful, TArray<FUniqueOfferId>(), FString(TEXT("FOnlineStoreV2Null::QueryOffersByFilter User invalid"))); })
40   Завершает вызов без значения
43 Вызывает QueryOffers(static_cast<const FUniqueNetIdNull&>(UserId), TArray<FUniqueOfferId>(), Delegate)
```

<a id="sym-555437"></a>

## FOnlineStoreV2Null::QueryOffersByFilter::__anon2f09f0090202

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineStoreV2InterfaceNull.cpp, строка 36 · function

```
FOnlineStoreV2Null::QueryOffersByFilter::__anon2f09f0090202()
```

Лямбда AST · строки 36–39

```
35 Захват лямбды — [Delegate]
37 Объявляет — const bool bWasSuccessful = false;
38 Вызывает Delegate.ExecuteIfBound(bWasSuccessful, TArray<FUniqueOfferId>(), FString(TEXT("FOnlineStoreV2Null::QueryOffersByFilter User invalid")))
```

<a id="sym-555438"></a>

## FOnlineStoreV2Null::QueryOffersById

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineStoreV2InterfaceNull.cpp, строка 46 · function

```
void FOnlineStoreV2Null::QueryOffersById(const FUniqueNetId & UserId,const TArray<FUniqueOfferId> & OfferIds,const FOnQueryOnlineStoreOffersComplete & Delegate)
```

AST · строки 46–69

```
48 Если (!UserId.IsValid())
50   Вызывает NullSubsystem.ExecuteNextTick([Delegate]() { const bool bWasSuccessful = false; Delegate.ExecuteIfBound(bWasSuccessful, TArray<FUniqueOfferId>(), FString(TEXT("FOnlineStoreV2Null::QueryOffersByFilter User invalid"))); })
55   Завершает вызов без значения
58 Если (OfferIds.Num() < 1)
60   Вызывает NullSubsystem.ExecuteNextTick([Delegate]() { constexpr bool bWasSuccessful = false; Delegate.ExecuteIfBound(bWasSuccessful, TArray<FUniqueOfferId>(), TEXT("FOnlineStoreV2Null::No OfferIds requested")); })
65   Завершает вызов без значения
68 Вызывает QueryOffers(static_cast<const FUniqueNetIdNull&>(UserId), OfferIds, Delegate)
```

<a id="sym-555439"></a>

## FOnlineStoreV2Null::QueryOffersById::__anon2f09f0090302

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineStoreV2InterfaceNull.cpp, строка 51 · function

```
FOnlineStoreV2Null::QueryOffersById::__anon2f09f0090302()
```

Лямбда AST · строки 51–54

```
50 Захват лямбды — [Delegate]
52 Объявляет — const bool bWasSuccessful = false;
53 Вызывает Delegate.ExecuteIfBound(bWasSuccessful, TArray<FUniqueOfferId>(), FString(TEXT("FOnlineStoreV2Null::QueryOffersByFilter User invalid")))
```

<a id="sym-555440"></a>

## FOnlineStoreV2Null::QueryOffersById::__anon2f09f0090402

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineStoreV2InterfaceNull.cpp, строка 61 · function

```
FOnlineStoreV2Null::QueryOffersById::__anon2f09f0090402()
```

Лямбда AST · строки 61–64

```
60 Захват лямбды — [Delegate]
62 Объявляет — constexpr bool bWasSuccessful = false;
63 Вызывает Delegate.ExecuteIfBound(bWasSuccessful, TArray<FUniqueOfferId>(), TEXT("FOnlineStoreV2Null::No OfferIds requested"))
```

<a id="sym-555441"></a>

## FOnlineStoreV2Null::QueryOffers

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineStoreV2InterfaceNull.cpp, строка 71 · function

```
void FOnlineStoreV2Null::QueryOffers(const FUniqueNetIdNull & NullUserId,const TArray<FUniqueOfferId> & OfferIds,const FOnQueryOnlineStoreOffersComplete & Delegate)
```

AST · строки 71–88

```
73 Объявляет — TWeakPtr<FOnlineStoreV2Null, ESPMode::ThreadSafe> WeakMe = AsShared();
75 Вызывает NullSubsystem.ExecuteNextTick([WeakMe, Delegate]() { FOnlineStoreV2NullPtr StrongThis = WeakMe.Pin(); if(StrongThis.IsValid()) { FOnlineError ResultStatus(true); TArray<FUniqueOfferId> FoundOffersData; StrongThis->AvailableOffers.GenerateKeyArray(FoundOffersData); Delegate.ExecuteIfBound(ResultStatus.bSucceeded, FoundOffersData, ResultStatus.ErrorMessage.ToString()); } })
```

<a id="sym-555442"></a>

## FOnlineStoreV2Null::QueryOffers::__anon2f09f0090502

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineStoreV2InterfaceNull.cpp, строка 76 · function

```
FOnlineStoreV2Null::QueryOffers::__anon2f09f0090502()
```

Лямбда AST · строки 76–87

```
75 Захват лямбды — [WeakMe, Delegate]
77 Объявляет — FOnlineStoreV2NullPtr StrongThis = WeakMe.Pin();
78 Если (StrongThis.IsValid())
80   Объявляет — FOnlineError ResultStatus(true);
82   Объявляет — TArray<FUniqueOfferId> FoundOffersData;
83   Вызывает StrongThis->AvailableOffers.GenerateKeyArray(FoundOffersData)
85   Вызывает Delegate.ExecuteIfBound(ResultStatus.bSucceeded, FoundOffersData, ResultStatus.ErrorMessage.ToString())
```

<a id="sym-555443"></a>

## FOnlineStoreV2Null::GetOffers

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineStoreV2InterfaceNull.cpp, строка 90 · function

```
void FOnlineStoreV2Null::GetOffers(TArray<FOnlineStoreOfferRef> & OutOffers) const
```

Передаёт управление AvailableOffers.GenerateValueArray с аргументами OutOffers. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает AvailableOffers.GenerateValueArray(OutOffers)
```

<a id="sym-555444"></a>

## FOnlineStoreV2Null::GetOffer

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineStoreV2InterfaceNull.cpp, строка 95 · function

```
TSharedPtr<FOnlineStoreOffer> FOnlineStoreV2Null::GetOffer(const FUniqueOfferId & OfferId) const
```

AST · строки 95–104

```
97 Объявляет — const FOnlineStoreOfferRef* const FoundOfferPtr = AvailableOffers.Find(OfferId);
98 Если (FoundOfferPtr == nullptr)
100   Возвращает nullptr
103 Возвращает *FoundOfferPtr
```

<a id="sym-555445"></a>

## FOnlineStoreV2Null::CreateFakeOffer

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineStoreV2InterfaceNull.cpp, строка 106 · function

```
void FOnlineStoreV2Null::CreateFakeOffer(const FString & Id,const FString & Title,const FString & Description,int32 Price)
```

AST · строки 106–117

```
108 Объявляет — TSharedRef<FOnlineStoreOffer> Offer = MakeShared<FOnlineStoreOffer>();
109 Записывает в Offer->OfferId значение Id
110 Записывает в Offer->Title значение FText::FromString(Title)
111 Записывает в Offer->Description значение FText::FromString(Description)
112 Записывает в Offer->NumericPrice значение Price
113 Записывает в Offer->RegularPrice значение Price
114 Записывает в Offer->CurrencyCode значение TEXT("USD")
116 Вызывает AvailableOffers.Add(Id, Offer)
```

<a id="sym-555446"></a>

## FOnlineStoreV2Null::FOnlineStoreV2Null

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineStoreV2InterfaceNull.h, строка 17 · prototype

```
FOnlineStoreV2Null::FOnlineStoreV2Null(FOnlineSubsystemNull & InNullSubsystem)
```

[Разбор связанной реализации](symbols-0556.md#sym-555432)

<a id="sym-555447"></a>

## FOnlineStoreV2Null::~FOnlineStoreV2Null

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineStoreV2InterfaceNull.h, строка 18 · prototype

```
FOnlineStoreV2Null::~FOnlineStoreV2Null()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-555448"></a>

## FOnlineStoreV2Null::QueryCategories

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineStoreV2InterfaceNull.h, строка 21 · prototype

```
void FOnlineStoreV2Null::QueryCategories(const FUniqueNetId & UserId,const FOnQueryOnlineStoreCategoriesComplete & Delegate)
```

[Разбор связанной реализации](symbols-0556.md#sym-555433)

<a id="sym-555449"></a>

## FOnlineStoreV2Null::GetCategories

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineStoreV2InterfaceNull.h, строка 22 · prototype

```
void FOnlineStoreV2Null::GetCategories(TArray<FOnlineStoreCategory> & OutCategories) const
```

[Разбор связанной реализации](symbols-0556.md#sym-555435)

<a id="sym-555450"></a>

## FOnlineStoreV2Null::QueryOffersByFilter

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineStoreV2InterfaceNull.h, строка 23 · prototype

```
void FOnlineStoreV2Null::QueryOffersByFilter(const FUniqueNetId & UserId,const FOnlineStoreFilter & Filter,const FOnQueryOnlineStoreOffersComplete & Delegate)
```

[Разбор связанной реализации](symbols-0556.md#sym-555436)

<a id="sym-555451"></a>

## FOnlineStoreV2Null::QueryOffersById

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineStoreV2InterfaceNull.h, строка 24 · prototype

```
void FOnlineStoreV2Null::QueryOffersById(const FUniqueNetId & UserId,const TArray<FUniqueOfferId> & OfferIds,const FOnQueryOnlineStoreOffersComplete & Delegate)
```

[Разбор связанной реализации](symbols-0556.md#sym-555438)

<a id="sym-555452"></a>

## FOnlineStoreV2Null::GetOffers

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineStoreV2InterfaceNull.h, строка 25 · prototype

```
void FOnlineStoreV2Null::GetOffers(TArray<FOnlineStoreOfferRef> & OutOffers) const
```

[Разбор связанной реализации](symbols-0556.md#sym-555443)

<a id="sym-555453"></a>

## FOnlineStoreV2Null::GetOffer

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineStoreV2InterfaceNull.h, строка 26 · prototype

```
TSharedPtr<FOnlineStoreOffer> FOnlineStoreV2Null::GetOffer(const FUniqueOfferId & OfferId) const
```

[Разбор связанной реализации](symbols-0556.md#sym-555444)

<a id="sym-555454"></a>

## FOnlineStoreV2Null::CreateFakeOffer

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineStoreV2InterfaceNull.h, строка 36 · prototype

```
void FOnlineStoreV2Null::CreateFakeOffer(const FString & Id,const FString & Title,const FString & Description,int32 Price)
```

[Разбор связанной реализации](symbols-0556.md#sym-555445)

<a id="sym-555455"></a>

## IMPLEMENT_MODULE

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemModuleNull.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FOnlineSubsystemNullModule,OnlineSubsystemNull)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-555456"></a>

## FOnlineFactoryNull::FOnlineFactoryNull

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemModuleNull.cpp, строка 15 · function

```
FOnlineFactoryNull::FOnlineFactoryNull()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-555457"></a>

## FOnlineFactoryNull::~FOnlineFactoryNull

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemModuleNull.cpp, строка 16 · function

```
FOnlineFactoryNull::~FOnlineFactoryNull()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-555458"></a>

## FOnlineFactoryNull::CreateSubsystem

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemModuleNull.cpp, строка 18 · function

```
IOnlineSubsystemPtr FOnlineFactoryNull::CreateSubsystem(FName InstanceName)
```

AST · строки 18–38

```
20 Объявляет — FOnlineSubsystemNullPtr OnlineSub = MakeShared<FOnlineSubsystemNull, ESPMode::ThreadSafe>(InstanceName);
21 Если (OnlineSub->IsEnabled())
23   Если (!OnlineSub->Init())
25     Вызывает UE_LOG_ONLINE(Warning, TEXT("Null API failed to initialize!"))
26     Вызывает OnlineSub->Shutdown()
27     Записывает в OnlineSub значение NULL
30 Иначе
32   Вызывает UE_LOG_ONLINE(Warning, TEXT("Null API disabled!"))
33   Вызывает OnlineSub->Shutdown()
34   Записывает в OnlineSub значение NULL
37 Возвращает OnlineSub
```

<a id="sym-555459"></a>

## FOnlineSubsystemNullModule::StartupModule

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemModuleNull.cpp, строка 41 · function

```
void FOnlineSubsystemNullModule::StartupModule()
```

AST · строки 41–48

```
43 Записывает в NullFactory значение new FOnlineFactoryNull()
46 Объявляет — FOnlineSubsystemModule& OSS = FModuleManager::GetModuleChecked<FOnlineSubsystemModule>("OnlineSubsystem");
47 Вызывает OSS.RegisterPlatformService(NULL_SUBSYSTEM, NullFactory)
```

<a id="sym-555460"></a>

## FOnlineSubsystemNullModule::ShutdownModule

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemModuleNull.cpp, строка 50 · function

```
void FOnlineSubsystemNullModule::ShutdownModule()
```

AST · строки 50–57

```
52 Объявляет — FOnlineSubsystemModule& OSS = FModuleManager::GetModuleChecked<FOnlineSubsystemModule>("OnlineSubsystem");
53 Вызывает OSS.UnregisterPlatformService(NULL_SUBSYSTEM)
55 Операция — delete NullFactory
56 Записывает в NullFactory значение NULL
```

<a id="sym-555461"></a>

## FOnlineSubsystemNull::GetSessionInterface

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNull.cpp, строка 31 · function

```
IOnlineSessionPtr FOnlineSubsystemNull::GetSessionInterface() const
```

AST · строки 31–34

```
33 Возвращает SessionInterface
```

<a id="sym-555462"></a>

## FOnlineSubsystemNull::GetFriendsInterface

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNull.cpp, строка 36 · function

```
IOnlineFriendsPtr FOnlineSubsystemNull::GetFriendsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 36–39

```
38 Возвращает nullptr
```

<a id="sym-555463"></a>

## FOnlineSubsystemNull::GetPartyInterface

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNull.cpp, строка 41 · function

```
IOnlinePartyPtr FOnlineSubsystemNull::GetPartyInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 41–44

```
43 Возвращает nullptr
```

<a id="sym-555464"></a>

## FOnlineSubsystemNull::GetGroupsInterface

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNull.cpp, строка 46 · function

```
IOnlineGroupsPtr FOnlineSubsystemNull::GetGroupsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 46–49

```
48 Возвращает nullptr
```

<a id="sym-555465"></a>

## FOnlineSubsystemNull::GetSharedCloudInterface

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNull.cpp, строка 51 · function

```
IOnlineSharedCloudPtr FOnlineSubsystemNull::GetSharedCloudInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 51–54

```
53 Возвращает nullptr
```

<a id="sym-555466"></a>

## FOnlineSubsystemNull::GetUserCloudInterface

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNull.cpp, строка 56 · function

```
IOnlineUserCloudPtr FOnlineSubsystemNull::GetUserCloudInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 56–59

```
58 Возвращает nullptr
```

<a id="sym-555467"></a>

## FOnlineSubsystemNull::GetEntitlementsInterface

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNull.cpp, строка 61 · function

```
IOnlineEntitlementsPtr FOnlineSubsystemNull::GetEntitlementsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 61–64

```
63 Возвращает nullptr
```

<a id="sym-555468"></a>

## FOnlineSubsystemNull::GetLeaderboardsInterface

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNull.cpp, строка 66 · function

```
IOnlineLeaderboardsPtr FOnlineSubsystemNull::GetLeaderboardsInterface() const
```

AST · строки 66–69

```
68 Возвращает LeaderboardsInterface
```

<a id="sym-555469"></a>

## FOnlineSubsystemNull::GetVoiceInterface

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNull.cpp, строка 71 · function

```
IOnlineVoicePtr FOnlineSubsystemNull::GetVoiceInterface() const
```

AST · строки 71–88

```
73 Ветка препроцессора — #if WITH_ENGINE
74   Если (VoiceInterface.IsValid() && !bVoiceInterfaceInitialized)
76     Если (!VoiceInterface->Init())
78       Записывает в VoiceInterface значение nullptr
81     Записывает в bVoiceInterfaceInitialized значение true
84   Возвращает VoiceInterface
85   Ветка препроцессора — #else //WITH_ENGINE
86     Возвращает nullptr
```

<a id="sym-555470"></a>

## FOnlineSubsystemNull::GetExternalUIInterface

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNull.cpp, строка 90 · function

```
IOnlineExternalUIPtr FOnlineSubsystemNull::GetExternalUIInterface() const
```

AST · строки 90–94

```
93 Возвращает ExternalUIInterface
```

<a id="sym-555471"></a>

## FOnlineSubsystemNull::GetTimeInterface

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNull.cpp, строка 96 · function

```
IOnlineTimePtr FOnlineSubsystemNull::GetTimeInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 96–99

```
98 Возвращает nullptr
```

<a id="sym-555472"></a>

## FOnlineSubsystemNull::GetIdentityInterface

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNull.cpp, строка 101 · function

```
IOnlineIdentityPtr FOnlineSubsystemNull::GetIdentityInterface() const
```

AST · строки 101–104

```
103 Возвращает IdentityInterface
```

<a id="sym-555473"></a>

## FOnlineSubsystemNull::GetTitleFileInterface

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNull.cpp, строка 106 · function

```
IOnlineTitleFilePtr FOnlineSubsystemNull::GetTitleFileInterface() const
```

AST · строки 106–109

```
108 Возвращает TitleFileInterface
```

<a id="sym-555474"></a>

## FOnlineSubsystemNull::GetStoreV2Interface

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNull.cpp, строка 111 · function

```
IOnlineStoreV2Ptr FOnlineSubsystemNull::GetStoreV2Interface() const
```

AST · строки 111–114

```
113 Возвращает StoreV2Interface
```

<a id="sym-555475"></a>

## FOnlineSubsystemNull::GetPurchaseInterface

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNull.cpp, строка 116 · function

```
IOnlinePurchasePtr FOnlineSubsystemNull::GetPurchaseInterface() const
```

AST · строки 116–119

```
118 Возвращает PurchaseInterface
```

<a id="sym-555476"></a>

## FOnlineSubsystemNull::GetEventsInterface

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNull.cpp, строка 121 · function

```
IOnlineEventsPtr FOnlineSubsystemNull::GetEventsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 121–124

```
123 Возвращает nullptr
```

<a id="sym-555477"></a>

## FOnlineSubsystemNull::GetAchievementsInterface

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNull.cpp, строка 126 · function

```
IOnlineAchievementsPtr FOnlineSubsystemNull::GetAchievementsInterface() const
```

AST · строки 126–129

```
128 Возвращает AchievementsInterface
```

<a id="sym-555478"></a>

## FOnlineSubsystemNull::GetSharingInterface

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNull.cpp, строка 131 · function

```
IOnlineSharingPtr FOnlineSubsystemNull::GetSharingInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 131–134

```
133 Возвращает nullptr
```

<a id="sym-555479"></a>

## FOnlineSubsystemNull::GetUserInterface

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNull.cpp, строка 136 · function

```
IOnlineUserPtr FOnlineSubsystemNull::GetUserInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 136–139

```
138 Возвращает nullptr
```

<a id="sym-555480"></a>

## FOnlineSubsystemNull::GetMessageInterface

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNull.cpp, строка 141 · function

```
IOnlineMessagePtr FOnlineSubsystemNull::GetMessageInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 141–144

```
143 Возвращает nullptr
```

<a id="sym-555481"></a>

## FOnlineSubsystemNull::GetPresenceInterface

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNull.cpp, строка 146 · function

```
IOnlinePresencePtr FOnlineSubsystemNull::GetPresenceInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 146–149

```
148 Возвращает nullptr
```

<a id="sym-555482"></a>

## FOnlineSubsystemNull::GetChatInterface

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNull.cpp, строка 151 · function

```
IOnlineChatPtr FOnlineSubsystemNull::GetChatInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 151–154

```
153 Возвращает nullptr
```

<a id="sym-555483"></a>

## FOnlineSubsystemNull::GetStatsInterface

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNull.cpp, строка 156 · function

```
IOnlineStatsPtr FOnlineSubsystemNull::GetStatsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 156–159

```
158 Возвращает nullptr
```

<a id="sym-555484"></a>

## FOnlineSubsystemNull::GetTurnBasedInterface

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNull.cpp, строка 161 · function

```
IOnlineTurnBasedPtr FOnlineSubsystemNull::GetTurnBasedInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 161–164

```
163 Возвращает nullptr
```

<a id="sym-555485"></a>

## FOnlineSubsystemNull::GetTournamentInterface

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNull.cpp, строка 166 · function

```
IOnlineTournamentPtr FOnlineSubsystemNull::GetTournamentInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 166–169

```
168 Возвращает nullptr
```

<a id="sym-555486"></a>

## FOnlineSubsystemNull::GetMessageSanitizer

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNull.cpp, строка 171 · function

```
IMessageSanitizerPtr FOnlineSubsystemNull::GetMessageSanitizer(int32 LocalUserNum,FString & OutAuthTypeToExclude) const
```

AST · строки 171–174

```
173 Возвращает MessageSanitizerInterface
```

<a id="sym-555487"></a>

## FOnlineSubsystemNull::Tick

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNull.cpp, строка 176 · function

```
bool FOnlineSubsystemNull::Tick(float DeltaTime)
```

AST · строки 176–208

```
178 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSubsystemNull_Tick)
180 Если (!FOnlineSubsystemImpl::Tick(DeltaTime))
182   Возвращает false
185 Если (OnlineAsyncTaskThreadRunnable)
187   Вызывает OnlineAsyncTaskThreadRunnable->GameTick()
190 Если (SessionInterface.IsValid())
192   Вызывает SessionInterface->Tick(DeltaTime)
195 Если (TitleFileInterface.IsValid())
197   Вызывает TitleFileInterface->Tick(DeltaTime)
200 Ветка препроцессора — #if WITH_ENGINE
201   Если (VoiceInterface.IsValid() && bVoiceInterfaceInitialized)
203     Вызывает VoiceInterface->Tick(DeltaTime)
207 Возвращает true
```

<a id="sym-555488"></a>

## FOnlineSubsystemNull::Init

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNull.cpp, строка 275 · function

```
bool FOnlineSubsystemNull::Init()
```

AST · строки 275–332

```
277 Объявляет — const bool bNullInit = true;
278 Если (bNullInit)
280   Объявляет — static bool bLoadedConfig = false;
281   Если (!bLoadedConfig)
283     Ветка препроцессора — #if WITH_ENGINE
285       Записывает в bLoadedConfig значение true
286       Вызывает GConfig->GetBool(TEXT("OnlineSubsystemNull"), TEXT("bAutoLoginAtStartup"), bAutoLoginAtStartup, GEngineIni)
287       Вызывает GConfig->GetBool(TEXT("OnlineSubsystemNull"), TEXT("bSupportExternalUI"), bSupportExternalUI, GEngineIni)
288       Вызывает GConfig->GetBool(TEXT("OnlineSubsystemNull"), TEXT("bRequireShowLoginUI"), bRequireShowLoginUI, GEngineIni)
289       Вызывает GConfig->GetBool(TEXT("OnlineSubsystemNull"), TEXT("bForceShowLoginUIUserChange"), bForceShowLoginUIUserChange, GEngineIni)
290       Вызывает GConfig->GetBool(TEXT("OnlineSubsystemNull"), TEXT("bRequireLoginCredentials"), bRequireLoginCredentials, GEngineIni)
291       Вызывает GConfig->GetBool(TEXT("OnlineSubsystemNull"), TEXT("bAddUserNumToNullId"), bAddUserNumToNullId, GEngineIni)
292       Вызывает GConfig->GetBool(TEXT("OnlineSubsystemNull"), TEXT("bForceStableNullId"), bForceStableNullId, GEngineIni)
293       Вызывает GConfig->GetBool(TEXT("OnlineSubsystemNull"), TEXT("bForceOfflineMode"), bForceOfflineMode, GEngineIni)
294       Вызывает GConfig->GetBool(TEXT("OnlineSubsystemNull"), TEXT("bOnlineRequiresSecondLogin"), bOnlineRequiresSecondLogin, GEngineIni)
296       Если (FParse::Param(FCommandLine::Get(), TEXT("StableNullID")))
298         Записывает в bForceStableNullId значение true
304   Записывает в OnlineAsyncTaskThreadRunnable значение new FOnlineAsyncTaskManagerNull(this)
305   Вызывает check(OnlineAsyncTaskThreadRunnable)
306   Записывает в OnlineAsyncTaskThread значение FForkProcessHelper::CreateForkableThread(OnlineAsyncTaskThreadRunnable, *FString::Printf(TEXT("OnlineAsyncTaskThreadNull %s(%d)"), *InstanceName.ToString(), TaskCounter.Increment()), 128 * 1024, TPri_Normal)
307   Вызывает check(OnlineAsyncTaskThread)
308   Вызывает UE_LOG_ONLINE(Verbose, TEXT("Created thread (ID:%d)."), OnlineAsyncTaskThread->GetThreadID())
310   Записывает в SessionInterface значение MakeShareable(new FOnlineSessionNull(this))
311   Записывает в LeaderboardsInterface значение MakeShareable(new FOnlineLeaderboardsNull(this))
312   Записывает в IdentityInterface значение MakeShareable(new FOnlineIdentityNull(this))
313   Если (bSupportExternalUI)
315     Записывает в ExternalUIInterface значение MakeShareable(new FOnlineExternalUINull(this))
317   Записывает в AchievementsInterface значение MakeShareable(new FOnlineAchievementsNull(this))
318   Ветка препроцессора — #if WITH_ENGINE
319     Записывает в VoiceInterface значение MakeShareable(new FOnlineVoiceImpl(this))
321   Записывает в StoreV2Interface значение MakeShareable(new FOnlineStoreV2Null(*this))
322   Записывает в PurchaseInterface значение MakeShareable(new FOnlinePurchaseNull(*this))
323   Записывает в MessageSanitizerInterface значение MakeShareable(new FMessageSanitizerNull())
324   Записывает в TitleFileInterface значение MakeShareable(new FOnlineTitleFileNull())
326 Иначе
328   Вызывает Shutdown()
331 Возвращает bNullInit
```

<a id="sym-555489"></a>

## FOnlineSubsystemNull::Shutdown

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNull.cpp, строка 334 · function

```
bool FOnlineSubsystemNull::Shutdown()
```

AST · строки 334–381

```
336 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineSubsystemNull::Shutdown()"))
338 Вызывает FOnlineSubsystemImpl::Shutdown()
340 Если (OnlineAsyncTaskThread)
343   Операция — delete OnlineAsyncTaskThread
344   Записывает в OnlineAsyncTaskThread значение nullptr
347 Если (OnlineAsyncTaskThreadRunnable)
349   Операция — delete OnlineAsyncTaskThreadRunnable
350   Записывает в OnlineAsyncTaskThreadRunnable значение nullptr
353 Ветка препроцессора — #if WITH_ENGINE
354   Если (VoiceInterface.IsValid() && bVoiceInterfaceInitialized)
356     Вызывает VoiceInterface->Shutdown()
360 Операция — #define DESTRUCT_INTERFACE(Interface) \ if (Interface.IsValid()) \ { \ ensure(Interface.IsUnique()); \ Interface = nullptr; \ }
368 Вызывает DESTRUCT_INTERFACE(PurchaseInterface)
369 Вызывает DESTRUCT_INTERFACE(StoreV2Interface)
370 Вызывает DESTRUCT_INTERFACE(VoiceInterface)
371 Вызывает DESTRUCT_INTERFACE(AchievementsInterface)
372 Вызывает DESTRUCT_INTERFACE(IdentityInterface)
373 Вызывает DESTRUCT_INTERFACE(LeaderboardsInterface)
374 Вызывает DESTRUCT_INTERFACE(SessionInterface)
375 Вызывает DESTRUCT_INTERFACE(MessageSanitizerInterface)
376 Вызывает DESTRUCT_INTERFACE(TitleFileInterface)
378 Операция — #undef DESTRUCT_INTERFACE
380 Возвращает true
```

<a id="sym-555490"></a>

## FOnlineSubsystemNull::GetAppId

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNull.cpp, строка 383 · function

```
FString FOnlineSubsystemNull::GetAppId() const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–386

```
385 Возвращает TEXT("")
```

<a id="sym-555491"></a>

## FOnlineSubsystemNull::Exec

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNull.cpp, строка 388 · function

```
bool FOnlineSubsystemNull::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 388–395

```
390 Если (FOnlineSubsystemImpl::Exec(InWorld, Cmd, Ar))
392   Возвращает true
394 Возвращает false
```

<a id="sym-555492"></a>

## FOnlineSubsystemNull::GetOnlineServiceName

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNull.cpp, строка 396 · function

```
FText FOnlineSubsystemNull::GetOnlineServiceName() const
```

Возвращает результат NSLOCTEXT с аргументами "OnlineSubsystemNull", "OnlineServiceName", "Null". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–399

```
398 Возвращает NSLOCTEXT("OnlineSubsystemNull", "OnlineServiceName", "Null")
```

<a id="sym-555493"></a>

## TEMP_UNIQUENETIDSTRING_SUBCLASS

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNullTypes.h, строка 12 · prototype

```
TEMP_UNIQUENETIDSTRING_SUBCLASS(FUniqueNetIdNull,NULL_SUBSYSTEM)
```

[Одноимённые определения макроса](macros.md#macro-1858)

Комментарий исходника

```
from OnlineSubsystemTypes.h
```

<a id="sym-555494"></a>

## FOnlineSessionInfoNull::FOnlineSessionInfoNull

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNullTypes.h, строка 20 · prototype

```
FOnlineSessionInfoNull::FOnlineSessionInfoNull(const FOnlineSessionInfoNull & Src)
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-555495"></a>

## FOnlineSessionInfoNull::operator =

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNullTypes.h, строка 21 · prototype

```
FOnlineSessionInfoNull & FOnlineSessionInfoNull::operator =(const FOnlineSessionInfoNull & Src)
```

Явное объявление · строки 21–21

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-555496"></a>

## FOnlineSessionInfoNull::Init

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNullTypes.h, строка 32 · prototype

```
void FOnlineSessionInfoNull::Init(const FOnlineSubsystemNull & Subsystem)
```

[Разбор связанной реализации](symbols-0556.md#sym-555294)

Комментарий исходника

```
Initialize a Null session info with the address of this machine
and an id for the session
```

<a id="sym-555497"></a>

## FOnlineSessionInfoNull::~FOnlineSessionInfoNull

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNullTypes.h, строка 41 · prototype

```
FOnlineSessionInfoNull::~FOnlineSessionInfoNull()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-555498"></a>

## FOnlineSessionInfoNull::operator ==

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNullTypes.h, строка 43 · function

```
bool FOnlineSessionInfoNull::operator ==(const FOnlineSessionInfoNull & Other) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–46

```
45 Возвращает false
```

<a id="sym-555499"></a>

## FOnlineSessionInfoNull::GetBytes

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNullTypes.h, строка 48 · function

```
const uint8 * FOnlineSessionInfoNull::GetBytes() const
```

AST · строки 48–51

```
50 Возвращает NULL
```

<a id="sym-555500"></a>

## FOnlineSessionInfoNull::GetSize

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNullTypes.h, строка 53 · function

```
int32 FOnlineSessionInfoNull::GetSize() const
```

AST · строки 53–56

```
55 Возвращает sizeof(uint64) + sizeof(TSharedPtr<class FInternetAddr>)
```

<a id="sym-555501"></a>

## FOnlineSessionInfoNull::IsValid

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNullTypes.h, строка 58 · function

```
bool FOnlineSessionInfoNull::IsValid() const
```

AST · строки 58–62

```
61 Возвращает HostAddr.IsValid() && HostAddr->IsValid()
```

<a id="sym-555502"></a>

## FOnlineSessionInfoNull::ToString

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNullTypes.h, строка 64 · function

```
FString FOnlineSessionInfoNull::ToString() const
```

Возвращает результат SessionId->ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает SessionId->ToString()
```

<a id="sym-555503"></a>

## FOnlineSessionInfoNull::ToDebugString

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNullTypes.h, строка 69 · function

```
FString FOnlineSessionInfoNull::ToDebugString() const
```

AST · строки 69–74

```
71 Возвращает FString::Printf(TEXT("HostIP: %s SessionId: %s"), HostAddr.IsValid() ? *HostAddr->ToString(true) : TEXT("INVALID"), *SessionId->ToDebugString())
```

<a id="sym-555504"></a>

## FOnlineSessionInfoNull::GetSessionId

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineSubsystemNullTypes.h, строка 76 · function

```
const FUniqueNetId & FOnlineSessionInfoNull::GetSessionId() const
```

Границы Ctags · строки 76–79

```
78 Возвращает *SessionId
```

<a id="sym-555505"></a>

## FTitleFileNullAsyncLoadLocalDevFile::DoWork

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineTitleFileNull.cpp, строка 11 · function

```
void FTitleFileNullAsyncLoadLocalDevFile::DoWork()
```

AST · строки 11–49

```
14 Объявляет — bool bLoadedFile = false;
16 Объявляет — FArchive* Reader = IFileManager::Get().CreateFileReader(*LocalDevFilePath, FILEREAD_Silent);
17 Если (Reader)
19   Объявляет — int64 SizeToRead = Reader->TotalSize();
20   Вызывает FileData.Reset(SizeToRead)
21   Вызывает FileData.AddUninitialized(SizeToRead)
23   Объявляет — uint8* FileDataPtr = FileData.GetData();
25   Объявляет — static const int64 ChunkSize = 100 * 1024;
27   Объявляет — int64 TotalBytesRead = 0;
28   Цикл с условием — while (SizeToRead > 0)
30     Объявляет — int64 Val = FMath::Min(SizeToRead, ChunkSize);
31     Вызывает Reader->Serialize(FileDataPtr + TotalBytesRead, Val)
32     Вызывает BytesRead.Add(Val)
33     Обновляет TotalBytesRead операцией += с Val
34     Обновляет SizeToRead операцией -= с Val
37   Вызывает ensure(SizeToRead == 0 && Reader->TotalSize() == TotalBytesRead)
38   Записывает в bLoadedFile значение Reader->Close()
39   Операция — delete Reader
41 Если (bLoadedFile)
43   Вызывает UE_LOG_ONLINE(Verbose, TEXT("async local ini read completed for file '%s'"), *LocalDevFilePath)
45 Иначе
47   Вызывает UE_LOG_ONLINE(Verbose, TEXT("async local ini read failed for file '%s'"), *LocalDevFilePath)
```

<a id="sym-555506"></a>

## FOnlineTitleFileNull::InitializeLocalFilesFromPerforceIfNeeded

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineTitleFileNull.cpp, строка 51 · function

```
void FOnlineTitleFileNull::InitializeLocalFilesFromPerforceIfNeeded()
```

AST · строки 51–108

```
53 Объявляет — constexpr TCHAR PerforceProtocol[] = TEXT("p4://");
54 Объявляет — constexpr int32 ProtocolLength = UE_ARRAY_COUNT(PerforceProtocol) - 1;
55 Объявляет — constexpr TCHAR HotfixDirBaseName[] = TEXT("Hotfix ");
57 Если (LocalPath.ToLower().StartsWith(PerforceProtocol))
59   Ветка препроцессора — #if PLATFORM_WINDOWS && !UE_BUILD_SHIPPING
60     Объявляет — TArray<FString> OldHotfixDirs;
61     Объявляет — FString FileMatch = FPaths::RemoveDuplicateSlashes(FString::Printf(TEXT("%s/%s*"), *FPaths::EngineIntermediateDir(), HotfixDirBaseName));
62     Вызывает IFileManager::Get().FindFiles(OldHotfixDirs, *FileMatch, /*Files=*/false, /*Dirs=*/true)
63     Перебор — for (const FString& DirectoryName : OldHotfixDirs)
65       Объявляет — FString PidString = DirectoryName;
66       Вызывает PidString.RemoveFromStart(HotfixDirBaseName)
67       Объявляет — int Pid = 0;
68       Вызывает LexFromString(Pid, *PidString)
69       Если (Pid != 0 && !FPlatformProcess::IsApplicationRunning(Pid))
71         Объявляет — FString FullPath = FPaths::EngineIntermediateDir() / DirectoryName;
72         Вызывает IPlatformFile::GetPlatformPhysical().DeleteDirectoryRecursively(*FullPath)
77     Объявляет — FString TempDirectory = FPaths::ConvertRelativePathToFull(FPaths::RemoveDuplicateSlashes(FString::Printf(TEXT("%s/%s%d"), *FPaths::EngineIntermediateDir(), HotfixDirBaseName, FPlatformProcess::GetCurrentProcessId())));
78     Вызывает FPaths::NormalizeDirectoryName(TempDirectory)
79     Вызывает FPaths::MakePlatformFilename(TempDirectory)
80     Если (IPlatformFile::GetPlatformPhysical().CreateDirectory(*TempDirectory))
82       Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_P4FetchHotfixFiles)
83       Записывает в bShouldDeleteLocalPath значение true
84       Объявляет — UE::HAL::FProcessStartInfo PerforceStartInfo;
85       Записывает в PerforceStartInfo.bHidden значение true
86       Объявляет — const TCHAR* PerforcePath = (*LocalPath) + ProtocolLength;
87       Объявляет — FString ArgumentsStr = FString::Printf(TEXT("/c \"p4 print -o ^\"%s\\*.ini^\" //%s/*.ini\""), *TempDirectory, PerforcePath);
88       Объявляет — TArray<FString> Results;
89       Объявляет — bool bSuccess = FMonitoredProcess::RunProcessSynchronous(TEXT("cmd"), ArgumentsStr, Results, /*Timeout=*/30.f);
90       Объявляет — FString OutputString = FString::Join(Results, TEXT("\n"));
91       Если (bSuccess && !OutputString.Contains(TEXT("no such file(s)")))
93         Записывает в LocalPath значение TempDirectory
95       Иначе
97         Записывает в bSuccess значение false
98         Вызывает IPlatformFile::GetPlatformPhysical().DeleteDirectoryRecursively(*TempDirectory)
99         Записывает в bShouldDeleteLocalPath значение false
100         Вызывает ensureMsgf(false, TEXT("Failed to retrieve hotfix files from %s. Perforce result: %s"), *LocalPath, *OutputString)
101         Вызывает LocalPath.Reset()
104     Ветка препроцессора — #else
105       Вызывает checkf(PLATFORM_WINDOWS, TEXT("Unexpected p4:// TitleFilePath on unsupported platform. Implement FOnlineTitleFileNull::InitializeLocalFilesFromPerforceIfNeeded() if required."))
```

<a id="sym-555507"></a>

## FOnlineTitleFileNull::FOnlineTitleFileNull

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineTitleFileNull.cpp, строка 110 · function

```
FOnlineTitleFileNull::FOnlineTitleFileNull()
```

AST · строки 110–117

```
113 Вызывает FParse::Value(FCommandLine::Get(), TEXT("TitleFileLocalPath="), LocalPath)
114 Записывает в bShouldDeleteLocalPath значение false
116 Вызывает InitializeLocalFilesFromPerforceIfNeeded()
```

<a id="sym-555508"></a>

## FOnlineTitleFileNull::~FOnlineTitleFileNull

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineTitleFileNull.cpp, строка 119 · function

```
FOnlineTitleFileNull::~FOnlineTitleFileNull()
```

AST · строки 119–126

```
121 Если (bShouldDeleteLocalPath)
123   Вызывает IPlatformFile::GetPlatformPhysical().DeleteDirectoryRecursively(*LocalPath)
124   Вызывает LocalPath.Reset()
```

<a id="sym-555509"></a>

## FOnlineTitleFileNull::GetFileContents

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineTitleFileNull.cpp, строка 128 · function

```
bool FOnlineTitleFileNull::GetFileContents(const FString & FileName,TArray<uint8> & FileContents)
```

AST · строки 128–143

```
130 Объявляет — const TArray<FCloudFile>* FilesPtr = &Files;
131 Если (FilesPtr != NULL)
133   Цикл — for (TArray<FCloudFile>::TConstIterator It(*FilesPtr); It; ++It)
135     Если (It->FileName == FileName)
137       Записывает в FileContents значение It->Data
138       Возвращает true
142 Возвращает false
```

<a id="sym-555510"></a>

## FOnlineTitleFileNull::ClearFiles

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineTitleFileNull.cpp, строка 145 · function

```
bool FOnlineTitleFileNull::ClearFiles()
```

AST · строки 145–158

```
147 Цикл — for (int Idx = 0; Idx < Files.Num(); Idx++)
149   Если (Files[Idx].AsyncState == EOnlineAsyncTaskState::InProgress)
151     Вызывает UE_LOG_ONLINE(Warning, TEXT("can't clear all files - '%s' has a pending async task!"), *Files[Idx].FileName)
152     Возвращает false
156 Вызывает Files.Empty()
157 Возвращает true
```

<a id="sym-555511"></a>

## FOnlineTitleFileNull::ClearFile

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineTitleFileNull.cpp, строка 160 · function

```
bool FOnlineTitleFileNull::ClearFile(const FString & FileName)
```

AST · строки 160–179

```
162 Цикл — for (int Idx = 0; Idx < Files.Num(); Idx++)
164   Если (Files[Idx].FileName == FileName)
166     Если (Files[Idx].AsyncState == EOnlineAsyncTaskState::InProgress)
168       Вызывает UE_LOG_ONLINE(Warning, TEXT("can't clear file '%s' - it has a pending async task!"), *Files[Idx].FileName)
169       Возвращает false
171     Иначе
173       Вызывает Files.RemoveAt(Idx)
174       Возвращает true
178 Возвращает false
```

<a id="sym-555512"></a>

## FOnlineTitleFileNull::DeleteCachedFiles

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineTitleFileNull.cpp, строка 181 · function

```
void FOnlineTitleFileNull::DeleteCachedFiles(bool bSkipEnumerated)
```

AST · строки 181–184

```
182 Пустое тело функции.
```

<a id="sym-555513"></a>

## FOnlineTitleFileNull::EnumerateFiles

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineTitleFileNull.cpp, строка 186 · function

```
bool FOnlineTitleFileNull::EnumerateFiles(const FPagedQuery & Page)
```

AST · строки 186–234

```
188 Если (LocalPath.IsEmpty())
190   Вызывает TriggerOnEnumerateFilesCompleteDelegates(false, TEXT("-TitleFileLocalPath= was not specified on the commandline."))
191   Возвращает false
194 Если (!IFileManager::Get().DirectoryExists(*LocalPath))
196   Вызывает ensureMsgf(false, TEXT("TitleFilePath does not exist. Path was: %s"), *LocalPath)
197   Вызывает TriggerOnEnumerateFilesCompleteDelegates(false, TEXT("-TitleFileLocalPath= was specified, but does not exist."))
198   Возвращает false
201 Объявляет — static int32 sFakeHash = 0;
203 Объявляет — TArray<FString> FoundFiles;
204 Вызывает IFileManager::Get().FindFiles(FoundFiles, *LocalPath, TEXT("*.*"))
205 Вызывает UE_LOG_ONLINE(Verbose, TEXT("EnumerateFiles using local file path founds %d files at '%s'"), FoundFiles.Num(), *LocalPath)
207 Объявляет — const FName NAME_SHA1(TEXT("SHA1"));
209 Вызывает FileHeaders.Empty()
210 Перебор — for (const FString& CurrFile : FoundFiles)
212   Объявляет — FString FullPath = FPaths::Combine(LocalPath, CurrFile);
213   Объявляет — uint8 Hash[20];
214   Вызывает FSHA1::GetFileSHAHash(*FullPath, Hash, false)
216   Объявляет — FCloudFileHeader FileHeader;
217   Записывает в FileHeader.Hash значение FString::Printf(TEXT("%d"), ++sFakeHash)
218   Записывает в FileHeader.HashType значение NAME_SHA1
219   Записывает в FileHeader.DLName значение FullPath
220   Записывает в FileHeader.FileName значение CurrFile
221   Записывает в FileHeader.URL значение "File://" + FullPath
222   Записывает в FileHeader.ChunkID значение 0
223   Объявляет — int64 FileSize = IFileManager::Get().FileSize(*FullPath);
224   Вызывает check(FileSize < INT_MAX)
225   Записывает в FileHeader.FileSize значение (int32)(FileSize)
228   Вызывает FileHeaders.Add(FileHeader)
232 Вызывает TriggerOnEnumerateFilesCompleteDelegates(true, TEXT(""))
233 Возвращает true
```

<a id="sym-555514"></a>

## FOnlineTitleFileNull::GetFileList

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineTitleFileNull.cpp, строка 236 · function

```
void FOnlineTitleFileNull::GetFileList(TArray<FCloudFileHeader> & OutFiles)
```

AST · строки 236–247

```
238 Объявляет — TArray<FCloudFileHeader>* FilesPtr = &FileHeaders;
239 Если (FilesPtr != NULL)
241   Записывает в OutFiles значение *FilesPtr
243 Иначе
245   Вызывает OutFiles.Empty()
```

<a id="sym-555515"></a>

## FOnlineTitleFileNull::ReadFile

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineTitleFileNull.cpp, строка 249 · function

```
bool FOnlineTitleFileNull::ReadFile(const FString & FileName)
```

AST · строки 249–271

```
251 Объявляет — bool bStarted = false;
253 Объявляет — FCloudFile* CloudFile = GetCloudFile(FileName, true);
254 Если (CloudFile->AsyncState == EOnlineAsyncTaskState::InProgress)
256   Вызывает UE_LOG_ONLINE(Verbose, TEXT("file read (local) is already in progress for file '%s'"), *FileName)
257   Возвращает true
260 Объявляет — FCloudFileHeader* CloudFileHeader = GetCloudFileHeader(FileName);
261 Если (CloudFileHeader != nullptr)
263   Объявляет — FAsyncTask<FTitleFileNullAsyncLoadLocalDevFile>* NewRead = new FAsyncTask<FTitleFileNullAsyncLoadLocalDevFile>(CloudFileHeader->FileName, CloudFileHeader->DLName);
265   Вызывает AsyncLocalDevReads.Add(NewRead)
266   Записывает в CloudFile->AsyncState значение EOnlineAsyncTaskState::InProgress
267   Вызывает NewRead->StartBackgroundTask()
268   Записывает в bStarted значение true
270 Возвращает bStarted
```

<a id="sym-555516"></a>

## FOnlineTitleFileNull::Tick

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineTitleFileNull.cpp, строка 273 · function

```
void FOnlineTitleFileNull::Tick(float DeltaTime)
```

AST · строки 273–303

```
275 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineTitleFileMcpV2_Tick)
276 Вызывает LLM_SCOPE_BYTAG(OnlineSubsystem)
278 Объявляет — TArray<int32> ItemsToRemove;
279 Вызывает ItemsToRemove.Reserve(AsyncLocalDevReads.Num())
282 Цикл — for (int32 TaskIdx = 0; TaskIdx < AsyncLocalDevReads.Num(); TaskIdx++)
284   Объявляет — FAsyncTask<FTitleFileNullAsyncLoadLocalDevFile>* ReadTask = AsyncLocalDevReads[TaskIdx];
285   Если (ReadTask->IsDone())
287     Вызывает ItemsToRemove.Add(TaskIdx)
288     Вызывает FinishReadFileLocalDevFile(ReadTask)
293 Цикл — for (int32 ItemIdx = ItemsToRemove.Num() - 1; ItemIdx >= 0; ItemIdx--)
295   Объявляет — const int32 TaskIdx = ItemsToRemove[ItemIdx];
296   Объявляет — FAsyncTask<FTitleFileNullAsyncLoadLocalDevFile>* TaskToDelete = AsyncLocalDevReads[TaskIdx];
297   Объявляет — const FTitleFileNullAsyncLoadLocalDevFile& TaskInfo = TaskToDelete->GetTask();
298   Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("removed local dev file read task for: %s (bytes read: %lld)"), *TaskInfo.LocalDevFileName, TaskInfo.BytesRead.GetValue())
299   Операция — delete TaskToDelete
300   Вызывает AsyncLocalDevReads.RemoveAtSwap(TaskIdx)
302 Вызывает ItemsToRemove.Empty()
```

<a id="sym-555517"></a>

## FOnlineTitleFileNull::GetCloudFileHeader

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineTitleFileNull.cpp, строка 305 · function

```
FCloudFileHeader * FOnlineTitleFileNull::GetCloudFileHeader(const FString & FileName)
```

AST · строки 305–319

```
307 Объявляет — FCloudFileHeader* CloudFileHeader = NULL;
309 Цикл — for (int Idx = 0; Idx < FileHeaders.Num(); Idx++)
311   Если (FileHeaders[Idx].DLName == FileName)
313     Записывает в CloudFileHeader значение &FileHeaders[Idx]
314     Выходит из ближайшего цикла или switch — break;
318 Возвращает CloudFileHeader
```

<a id="sym-555518"></a>

## FOnlineTitleFileNull::GetCloudFile

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineTitleFileNull.cpp, строка 321 · function

```
FCloudFile * FOnlineTitleFileNull::GetCloudFile(const FString & FileName,bool bCreateIfMissing)
```

AST · строки 321–337

```
323 Объявляет — FCloudFile* CloudFile = NULL;
324 Цикл — for (int Idx = 0; Idx < Files.Num(); Idx++)
326   Если (Files[Idx].FileName == FileName)
328     Записывает в CloudFile значение &Files[Idx]
329     Выходит из ближайшего цикла или switch — break;
332 Если (CloudFile == NULL && bCreateIfMissing)
334   Записывает в CloudFile значение new(Files)FCloudFile(FileName)
336 Возвращает CloudFile
```

<a id="sym-555519"></a>

## FOnlineTitleFileNull::FinishReadFileLocalDevFile

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineTitleFileNull.cpp, строка 340 · function

```
void FOnlineTitleFileNull::FinishReadFileLocalDevFile(FAsyncTask<FTitleFileNullAsyncLoadLocalDevFile> * Task)
```

AST · строки 340–356

```
342 Объявляет — const FTitleFileNullAsyncLoadLocalDevFile& TaskInfo = Task->GetTask();
343 Объявляет — FCloudFileHeader* CloudFileHeader = GetCloudFileHeader(TaskInfo.LocalDevFilePath);
344 Объявляет — FCloudFile* CloudFile = GetCloudFile(TaskInfo.LocalDevFilePath, true);
345 Если (CloudFileHeader != nullptr && CloudFile != nullptr)
347   Записывает в CloudFile->Data значение TaskInfo.FileData
348   Записывает в CloudFile->AsyncState значение EOnlineAsyncTaskState::Done
349   Записывает в CloudFileHeader->Hash значение TaskInfo.LocalHashStr
350   Вызывает TriggerOnReadFileCompleteDelegates(true, TaskInfo.LocalDevFilePath)
352 Иначе
354   Вызывает UE_LOG_ONLINE(Warning, TEXT("failed to read '%s' from given local Dev path!"), *TaskInfo.LocalDevFileName)
```

<a id="sym-555520"></a>

## FTitleFileNullAsyncLoadLocalDevFile::FTitleFileNullAsyncLoadLocalDevFile

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineTitleFileNull.h, строка 25 · function

```
FTitleFileNullAsyncLoadLocalDevFile::FTitleFileNullAsyncLoadLocalDevFile(const FString & FileName,const FString & FullPath)
```

AST · строки 25–30

```
25 Инициализирует — : LocalDevFileName(FileName), LocalDevFilePath(FullPath)
28 Пустое тело функции.
```

<a id="sym-555521"></a>

## FTitleFileNullAsyncLoadLocalDevFile::DoWork

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineTitleFileNull.h, строка 32 · prototype

```
void FTitleFileNullAsyncLoadLocalDevFile::DoWork()
```

[Разбор связанной реализации](symbols-0556.md#sym-555505)

<a id="sym-555522"></a>

## FTitleFileNullAsyncLoadLocalDevFile::GetStatId

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineTitleFileNull.h, строка 34 · function

```
TStatId FTitleFileNullAsyncLoadLocalDevFile::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FTitleFileNullAsyncLoadLocalDevFile, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FTitleFileNullAsyncLoadLocalDevFile, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-555523"></a>

## FOnlineTitleFileNull::FOnlineTitleFileNull

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineTitleFileNull.h, строка 45 · prototype

```
FOnlineTitleFileNull::FOnlineTitleFileNull()
```

[Разбор связанной реализации](symbols-0556.md#sym-555507)

<a id="sym-555524"></a>

## FOnlineTitleFileNull::~FOnlineTitleFileNull

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineTitleFileNull.h, строка 46 · prototype

```
FOnlineTitleFileNull::~FOnlineTitleFileNull()
```

[Разбор связанной реализации](symbols-0556.md#sym-555508)

<a id="sym-555525"></a>

## FOnlineTitleFileNull::GetFileContents

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineTitleFileNull.h, строка 49 · prototype

```
bool FOnlineTitleFileNull::GetFileContents(const FString & FileName,TArray<uint8> & FileContents)
```

[Разбор связанной реализации](symbols-0556.md#sym-555509)

<a id="sym-555526"></a>

## FOnlineTitleFileNull::ClearFiles

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineTitleFileNull.h, строка 50 · prototype

```
bool FOnlineTitleFileNull::ClearFiles()
```

[Разбор связанной реализации](symbols-0556.md#sym-555510)

<a id="sym-555527"></a>

## FOnlineTitleFileNull::ClearFile

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineTitleFileNull.h, строка 51 · prototype

```
bool FOnlineTitleFileNull::ClearFile(const FString & FileName)
```

[Разбор связанной реализации](symbols-0556.md#sym-555511)

<a id="sym-555528"></a>

## FOnlineTitleFileNull::DeleteCachedFiles

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineTitleFileNull.h, строка 52 · prototype

```
void FOnlineTitleFileNull::DeleteCachedFiles(bool bSkipEnumerated)
```

[Разбор связанной реализации](symbols-0556.md#sym-555512)

<a id="sym-555529"></a>

## FOnlineTitleFileNull::EnumerateFiles

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineTitleFileNull.h, строка 53 · prototype

```
bool FOnlineTitleFileNull::EnumerateFiles(const FPagedQuery & Page)
```

[Разбор связанной реализации](symbols-0556.md#sym-555513)

<a id="sym-555530"></a>

## FOnlineTitleFileNull::GetFileList

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineTitleFileNull.h, строка 54 · prototype

```
void FOnlineTitleFileNull::GetFileList(TArray<FCloudFileHeader> & OutFiles)
```

[Разбор связанной реализации](symbols-0556.md#sym-555514)

<a id="sym-555531"></a>

## FOnlineTitleFileNull::ReadFile

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineTitleFileNull.h, строка 55 · prototype

```
bool FOnlineTitleFileNull::ReadFile(const FString & FileName)
```

[Разбор связанной реализации](symbols-0556.md#sym-555515)

<a id="sym-555532"></a>

## FOnlineTitleFileNull::Tick

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineTitleFileNull.h, строка 57 · prototype

```
void FOnlineTitleFileNull::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0556.md#sym-555516)

<a id="sym-555533"></a>

## FOnlineTitleFileNull::GetCloudFileHeader

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineTitleFileNull.h, строка 70 · prototype

```
FCloudFileHeader * FOnlineTitleFileNull::GetCloudFileHeader(const FString & FileName)
```

[Разбор связанной реализации](symbols-0556.md#sym-555517)

Комментарий исходника

```
these are all copied from OnlineTitleMcp, and maybe could be shared somehow
```

<a id="sym-555534"></a>

## FOnlineTitleFileNull::GetCloudFile

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineTitleFileNull.h, строка 71 · prototype

```
FCloudFile * FOnlineTitleFileNull::GetCloudFile(const FString & FileName,bool bCreateIfMissing)
```

[Разбор связанной реализации](symbols-0556.md#sym-555518)

<a id="sym-555535"></a>

## FOnlineTitleFileNull::FinishReadFileLocalDevFile

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineTitleFileNull.h, строка 73 · prototype

```
void FOnlineTitleFileNull::FinishReadFileLocalDevFile(FAsyncTask<FTitleFileNullAsyncLoadLocalDevFile> * Task)
```

[Разбор связанной реализации](symbols-0556.md#sym-555519)

Комментарий исходника

```
Completes the async operation for the local dev file read. Similar to above but without any cloud connection.
```

<a id="sym-555536"></a>

## FOnlineTitleFileNull::InitializeLocalFilesFromPerforceIfNeeded

Plugins/Online/OnlineSubsystemNull/Source/Private/OnlineTitleFileNull.h, строка 76 · prototype

```
void FOnlineTitleFileNull::InitializeLocalFilesFromPerforceIfNeeded()
```

[Разбор связанной реализации](symbols-0556.md#sym-555506)

Комментарий исходника

```
Special handling for "p4://" title file paths
```

<a id="sym-555537"></a>

## FOnlineSessionNullMultiSessionLANDiscovery::RunTest

Plugins/Online/OnlineSubsystemNull/Source/Private/Tests/OnlineSessionNullLANTest.cpp, строка 27 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FOnlineSessionNullMultiSessionLANDiscovery,"System.Engine.Online.OnlineSubsystemNull.Session.MultiSessionLANDiscovery",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FOnlineSessionNullMultiSessionLANDiscovery::RunTest(const FString & Parameters)
```

AST · строки 27–170

```
30 Объявляет — TSharedRef<FOnlineSubsystemNull> HostSubsystem = MakeShared<FOnlineSubsystemNull>(FName(TEXT("TestHost")));
31 Объявляет — TSharedRef<FOnlineSubsystemNull> SearchSubsystem = MakeShared<FOnlineSubsystemNull>(FName(TEXT("TestSearcher")));
33 Если (!HostSubsystem->Init() || !SearchSubsystem->Init())
35   Вызывает AddError(TEXT("Failed to initialize one or both Null subsystem instances."))
36   Вызывает HostSubsystem->Shutdown()
37   Вызывает SearchSubsystem->Shutdown()
38   Возвращает false
41 Объявляет — IOnlineSessionPtr HostSessionInt = HostSubsystem->GetSessionInterface();
42 Объявляет — IOnlineSessionPtr SearchSessionInt = SearchSubsystem->GetSessionInterface();
44 Если (!HostSessionInt.IsValid() || !SearchSessionInt.IsValid())
46   Вызывает AddError(TEXT("Failed to get session interface from one or both subsystems."))
47   Вызывает HostSessionInt.Reset()
48   Вызывает SearchSessionInt.Reset()
49   Вызывает HostSubsystem->Shutdown()
50   Вызывает SearchSubsystem->Shutdown()
51   Возвращает false
56 Объявляет — FOnlineSessionSettings SessionSettingsA;
57 Записывает в SessionSettingsA.NumPublicConnections значение 4
58 Записывает в SessionSettingsA.bIsLANMatch значение true
59 Записывает в SessionSettingsA.bShouldAdvertise значение true
60 Записывает в SessionSettingsA.bAllowJoinInProgress значение true
61 Записывает в SessionSettingsA.bAllowJoinViaPresence значение true
63 Объявляет — FOnlineSessionSettings SessionSettingsB;
64 Записывает в SessionSettingsB.NumPublicConnections значение 4
65 Записывает в SessionSettingsB.bIsLANMatch значение true
66 Записывает в SessionSettingsB.bShouldAdvertise значение true
67 Записывает в SessionSettingsB.bAllowJoinInProgress значение true
68 Записывает в SessionSettingsB.bAllowJoinViaPresence значение true
70 Объявляет — const FName SessionNameA = NAME_GameSession;
71 Объявляет — const FName SessionNameB = FName(TEXT("PartySession"));
73 Объявляет — bool bCreatedA = HostSessionInt->CreateSession(0, SessionNameA, SessionSettingsA);
74 Объявляет — bool bCreatedB = HostSessionInt->CreateSession(0, SessionNameB, SessionSettingsB);
76 Если (!bCreatedA || !bCreatedB)
78   Вызывает AddError(FString::Printf(TEXT("Failed to create host sessions (A=%d, B=%d)."), bCreatedA, bCreatedB))
79   Вызывает HostSessionInt.Reset()
80   Вызывает SearchSessionInt.Reset()
81   Вызывает HostSubsystem->Shutdown()
82   Вызывает SearchSubsystem->Shutdown()
83   Возвращает false
88 Объявляет — TSharedRef<FOnlineSessionSearch> SearchSettings = MakeShared<FOnlineSessionSearch>();
89 Записывает в SearchSettings->bIsLanQuery значение true
90 Записывает в SearchSettings->MaxSearchResults значение 10
92 Объявляет — bool bSearchStarted = SearchSessionInt->FindSessions(0, SearchSettings);
93 Если (!bSearchStarted)
95   Вызывает AddError(TEXT("Failed to start LAN session search."))
96   Вызывает HostSessionInt->DestroySession(SessionNameA)
97   Вызывает HostSessionInt->DestroySession(SessionNameB)
98   Вызывает HostSessionInt.Reset()
99   Вызывает SearchSessionInt.Reset()
100   Вызывает HostSubsystem->Shutdown()
101   Вызывает SearchSubsystem->Shutdown()
102   Возвращает false
107 Объявляет — const double TimeoutSeconds = 8.0;
108 Объявляет — const double StartTime = FPlatformTime::Seconds();
109 Объявляет — const float TickDelta = 0.016f;
111 Цикл с условием — while (SearchSettings->SearchState == EOnlineAsyncTaskState::InProgress)
113   Вызывает HostSubsystem->Tick(TickDelta)
114   Вызывает SearchSubsystem->Tick(TickDelta)
116   Вызывает FPlatformProcess::Sleep(TickDelta)
118   Если (FPlatformTime::Seconds() - StartTime > TimeoutSeconds)
120     Вызывает AddError(TEXT("LAN search timed out before completing."))
121     Выходит из ближайшего цикла или switch — break;
127 Объявляет — const int32 NumResults = SearchSettings->SearchResults.Num();
128 Вызывает UE_LOGF(LogTemp, Log, "[UE-178220 Test] Search returned %d result(s).", NumResults)
130 Если (NumResults < 2)
132   Вызывает AddError(FString::Printf( TEXT("Expected at least 2 search results but got %d. " "This indicates the multi-session LAN discovery fix may not be working."), NumResults))
137 Иначе
140   Объявляет — TSet<FString> UniqueSessionIds;
141   Перебор — for (const FOnlineSessionSearchResult& Result : SearchSettings->SearchResults)
143     Объявляет — FString SessionId = Result.Session.GetSessionIdStr();
144     Вызывает UE_LOGF(LogTemp, Log, "[UE-178220 Test] Found session: %ls", *SessionId)
145     Вызывает UniqueSessionIds.Add(SessionId)
148   Если (UniqueSessionIds.Num() < 2)
150     Вызывает AddError(TEXT("Search results contain duplicate SessionIds - expected distinct sessions."))
152   Иначе
154     Вызывает UE_LOGF(LogTemp, Log, "[UE-178220 Test] PASSED: Found %d unique sessions.", UniqueSessionIds.Num())
161 Вызывает HostSessionInt->DestroySession(SessionNameA)
162 Вызывает HostSessionInt->DestroySession(SessionNameB)
163 Вызывает HostSessionInt.Reset()
164 Вызывает SearchSessionInt.Reset()
166 Вызывает HostSubsystem->Shutdown()
167 Вызывает SearchSubsystem->Shutdown()
169 Возвращает true
```

<a id="sym-555538"></a>

## FOnlineVoiceImplNull::FOnlineVoiceImplNull

Plugins/Online/OnlineSubsystemNull/Source/Private/VoiceInterfaceNull.h, строка 14 · function

```
FOnlineVoiceImplNull::FOnlineVoiceImplNull(class IOnlineSubsystem * InOnlineSubsystem)
```

AST · строки 14–17

```
14 Инициализирует — : FOnlineVoiceImpl(InOnlineSubsystem)
16 Пустое тело функции.
```

<a id="sym-555539"></a>

## FOnlineVoiceImplNull::~FOnlineVoiceImplNull

Plugins/Online/OnlineSubsystemNull/Source/Private/VoiceInterfaceNull.h, строка 19 · prototype

```
FOnlineVoiceImplNull::~FOnlineVoiceImplNull()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-555540"></a>

## FOnlineSubsystemNull::~FOnlineSubsystemNull

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNull.h, строка 44 · prototype

```
FOnlineSubsystemNull::~FOnlineSubsystemNull()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-555541"></a>

## FOnlineSubsystemNull::GetSessionInterface

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNull.h, строка 48 · prototype

```
UE_API IOnlineSessionPtr FOnlineSubsystemNull::GetSessionInterface() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555461)

<a id="sym-555542"></a>

## FOnlineSubsystemNull::GetFriendsInterface

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNull.h, строка 49 · prototype

```
UE_API IOnlineFriendsPtr FOnlineSubsystemNull::GetFriendsInterface() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555462)

<a id="sym-555543"></a>

## FOnlineSubsystemNull::GetPartyInterface

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNull.h, строка 50 · prototype

```
UE_API IOnlinePartyPtr FOnlineSubsystemNull::GetPartyInterface() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555463)

<a id="sym-555544"></a>

## FOnlineSubsystemNull::GetGroupsInterface

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNull.h, строка 51 · prototype

```
UE_API IOnlineGroupsPtr FOnlineSubsystemNull::GetGroupsInterface() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555464)

<a id="sym-555545"></a>

## FOnlineSubsystemNull::GetSharedCloudInterface

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNull.h, строка 52 · prototype

```
UE_API IOnlineSharedCloudPtr FOnlineSubsystemNull::GetSharedCloudInterface() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555465)

<a id="sym-555546"></a>

## FOnlineSubsystemNull::GetUserCloudInterface

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNull.h, строка 53 · prototype

```
UE_API IOnlineUserCloudPtr FOnlineSubsystemNull::GetUserCloudInterface() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555466)

<a id="sym-555547"></a>

## FOnlineSubsystemNull::GetEntitlementsInterface

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNull.h, строка 54 · prototype

```
UE_API IOnlineEntitlementsPtr FOnlineSubsystemNull::GetEntitlementsInterface() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555467)

<a id="sym-555548"></a>

## FOnlineSubsystemNull::GetLeaderboardsInterface

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNull.h, строка 55 · prototype

```
UE_API IOnlineLeaderboardsPtr FOnlineSubsystemNull::GetLeaderboardsInterface() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555468)

<a id="sym-555549"></a>

## FOnlineSubsystemNull::GetVoiceInterface

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNull.h, строка 56 · prototype

```
UE_API IOnlineVoicePtr FOnlineSubsystemNull::GetVoiceInterface() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555469)

<a id="sym-555550"></a>

## FOnlineSubsystemNull::GetExternalUIInterface

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNull.h, строка 57 · prototype

```
UE_API IOnlineExternalUIPtr FOnlineSubsystemNull::GetExternalUIInterface() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555470)

<a id="sym-555551"></a>

## FOnlineSubsystemNull::GetTimeInterface

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNull.h, строка 58 · prototype

```
UE_API IOnlineTimePtr FOnlineSubsystemNull::GetTimeInterface() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555471)

<a id="sym-555552"></a>

## FOnlineSubsystemNull::GetIdentityInterface

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNull.h, строка 59 · prototype

```
UE_API IOnlineIdentityPtr FOnlineSubsystemNull::GetIdentityInterface() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555472)

<a id="sym-555553"></a>

## FOnlineSubsystemNull::GetTitleFileInterface

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNull.h, строка 60 · prototype

```
UE_API IOnlineTitleFilePtr FOnlineSubsystemNull::GetTitleFileInterface() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555473)

<a id="sym-555554"></a>

## FOnlineSubsystemNull::GetStoreV2Interface

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNull.h, строка 61 · prototype

```
UE_API IOnlineStoreV2Ptr FOnlineSubsystemNull::GetStoreV2Interface() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555474)

<a id="sym-555555"></a>

## FOnlineSubsystemNull::GetPurchaseInterface

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNull.h, строка 62 · prototype

```
UE_API IOnlinePurchasePtr FOnlineSubsystemNull::GetPurchaseInterface() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555475)

<a id="sym-555556"></a>

## FOnlineSubsystemNull::GetEventsInterface

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNull.h, строка 63 · prototype

```
UE_API IOnlineEventsPtr FOnlineSubsystemNull::GetEventsInterface() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555476)

<a id="sym-555557"></a>

## FOnlineSubsystemNull::GetAchievementsInterface

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNull.h, строка 64 · prototype

```
UE_API IOnlineAchievementsPtr FOnlineSubsystemNull::GetAchievementsInterface() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555477)

<a id="sym-555558"></a>

## FOnlineSubsystemNull::GetSharingInterface

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNull.h, строка 65 · prototype

```
UE_API IOnlineSharingPtr FOnlineSubsystemNull::GetSharingInterface() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555478)

<a id="sym-555559"></a>

## FOnlineSubsystemNull::GetUserInterface

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNull.h, строка 66 · prototype

```
UE_API IOnlineUserPtr FOnlineSubsystemNull::GetUserInterface() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555479)

<a id="sym-555560"></a>

## FOnlineSubsystemNull::GetMessageInterface

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNull.h, строка 67 · prototype

```
UE_API IOnlineMessagePtr FOnlineSubsystemNull::GetMessageInterface() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555480)

<a id="sym-555561"></a>

## FOnlineSubsystemNull::GetPresenceInterface

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNull.h, строка 68 · prototype

```
UE_API IOnlinePresencePtr FOnlineSubsystemNull::GetPresenceInterface() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555481)

<a id="sym-555562"></a>

## FOnlineSubsystemNull::GetChatInterface

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNull.h, строка 69 · prototype

```
UE_API IOnlineChatPtr FOnlineSubsystemNull::GetChatInterface() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555482)

<a id="sym-555563"></a>

## FOnlineSubsystemNull::GetStatsInterface

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNull.h, строка 70 · prototype

```
UE_API IOnlineStatsPtr FOnlineSubsystemNull::GetStatsInterface() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555483)

<a id="sym-555564"></a>

## FOnlineSubsystemNull::GetTurnBasedInterface

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNull.h, строка 71 · prototype

```
UE_API IOnlineTurnBasedPtr FOnlineSubsystemNull::GetTurnBasedInterface() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555484)

<a id="sym-555565"></a>

## FOnlineSubsystemNull::GetTournamentInterface

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNull.h, строка 72 · prototype

```
UE_API IOnlineTournamentPtr FOnlineSubsystemNull::GetTournamentInterface() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555485)

<a id="sym-555566"></a>

## FOnlineSubsystemNull::GetMessageSanitizer

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNull.h, строка 73 · prototype

```
UE_API IMessageSanitizerPtr FOnlineSubsystemNull::GetMessageSanitizer(int32 LocalUserNum,FString & OutAuthTypeToExclude) const
```

[Разбор связанной реализации](symbols-0556.md#sym-555486)

<a id="sym-555567"></a>

## FOnlineSubsystemNull::Init

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNull.h, строка 75 · prototype

```
UE_API bool FOnlineSubsystemNull::Init()
```

[Разбор связанной реализации](symbols-0556.md#sym-555488)

<a id="sym-555568"></a>

## FOnlineSubsystemNull::Shutdown

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNull.h, строка 76 · prototype

```
UE_API bool FOnlineSubsystemNull::Shutdown()
```

[Разбор связанной реализации](symbols-0556.md#sym-555489)

<a id="sym-555569"></a>

## FOnlineSubsystemNull::GetAppId

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNull.h, строка 77 · prototype

```
UE_API FString FOnlineSubsystemNull::GetAppId() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555490)

<a id="sym-555570"></a>

## FOnlineSubsystemNull::Exec

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNull.h, строка 78 · prototype

```
UE_API bool FOnlineSubsystemNull::Exec(class UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0556.md#sym-555491)

<a id="sym-555571"></a>

## FOnlineSubsystemNull::GetOnlineServiceName

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNull.h, строка 79 · prototype

```
UE_API FText FOnlineSubsystemNull::GetOnlineServiceName() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555492)

<a id="sym-555572"></a>

## FOnlineSubsystemNull::Tick

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNull.h, строка 83 · prototype

```
UE_API bool FOnlineSubsystemNull::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0556.md#sym-555487)

<a id="sym-555573"></a>

## FOnlineSubsystemNull::FOnlineSubsystemNull

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNull.h, строка 91 · function

```
FOnlineSubsystemNull::FOnlineSubsystemNull(FName InInstanceName)
```

AST · строки 91–104

```
91 Инициализирует — : FOnlineSubsystemImpl(NULL_SUBSYSTEM, InInstanceName), SessionInterface(nullptr), VoiceInterface(nullptr), bVoiceInterfaceInitialized(false), LeaderboardsInterface(nullptr), IdentityInterface(nullptr), AchievementsInterface(nullptr), StoreV2Interface(nullptr), MessageSanitizerInterface(nullptr), TitleFileInterface(nullptr), OnlineAsyncTaskThreadRunnable(nullptr), OnlineAsyncTaskThread(nullptr)
104 Пустое тело функции.
```

<a id="sym-555574"></a>

## FOnlineSubsystemNullModule::FOnlineSubsystemNullModule

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNullModule.h, строка 21 · function

```
FOnlineSubsystemNullModule::FOnlineSubsystemNullModule()
```

AST · строки 21–23

```
21 Инициализирует — : NullFactory(NULL)
23 Пустое тело функции.
```

<a id="sym-555575"></a>

## FOnlineSubsystemNullModule::~FOnlineSubsystemNullModule

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNullModule.h, строка 25 · prototype

```
FOnlineSubsystemNullModule::~FOnlineSubsystemNullModule()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-555576"></a>

## FOnlineSubsystemNullModule::StartupModule

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNullModule.h, строка 29 · prototype

```
void FOnlineSubsystemNullModule::StartupModule()
```

[Разбор связанной реализации](symbols-0556.md#sym-555459)

<a id="sym-555577"></a>

## FOnlineSubsystemNullModule::ShutdownModule

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNullModule.h, строка 30 · prototype

```
void FOnlineSubsystemNullModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0556.md#sym-555460)

<a id="sym-555578"></a>

## FOnlineSubsystemNullModule::SupportsDynamicReloading

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNullModule.h, строка 31 · function

```
bool FOnlineSubsystemNullModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–34

```
33 Возвращает false
```

<a id="sym-555579"></a>

## FOnlineSubsystemNullModule::SupportsAutomaticShutdown

Plugins/Online/OnlineSubsystemNull/Source/Public/OnlineSubsystemNullModule.h, строка 36 · function

```
bool FOnlineSubsystemNullModule::SupportsAutomaticShutdown()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–39

```
38 Возвращает false
```

<a id="sym-555580"></a>

## FNboSerializeToBufferSteam::FNboSerializeToBufferSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/NboSerializerSteam.h, строка 15 · function

```
FNboSerializeToBufferSteam::FNboSerializeToBufferSteam()
```

AST · строки 15–18

```
15 Инициализирует — : FNboSerializeToBufferOSS(512)
17 Пустое тело функции.
```

<a id="sym-555581"></a>

## FNboSerializeToBufferSteam::FNboSerializeToBufferSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/NboSerializerSteam.h, строка 21 · function

```
FNboSerializeToBufferSteam::FNboSerializeToBufferSteam(uint32 Size)
```

AST · строки 21–24

```
21 Инициализирует — : FNboSerializeToBufferOSS(Size)
23 Пустое тело функции.
```

<a id="sym-555582"></a>

## operator <<

Plugins/Online/OnlineSubsystemSteam/Source/Private/NboSerializerSteam.h, строка 29 · function

```
FNboSerializeToBufferSteam & operator <<(FNboSerializeToBufferSteam & Ar,const FOnlineSessionInfoSteam & SessionInfo)
```

Границы Ctags · строки 29–36

```
31 Вызывает check(SessionInfo.HostAddr.IsValid())
33 Операция — ((FNboSerializeToBuffer&)Ar) << *SessionInfo.HostAddr
34 Операция — ((FNboSerializeToBuffer&)Ar) << SessionInfo.SessionId->UniqueNetId
35 Возвращает Ar
```

<a id="sym-555583"></a>

## FNboSerializeFromBufferSteam::FNboSerializeFromBufferSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/NboSerializerSteam.h, строка 48 · function

```
FNboSerializeFromBufferSteam::FNboSerializeFromBufferSteam(uint8 * Packet,int32 Length)
```

AST · строки 48–51

```
48 Инициализирует — : FNboSerializeFromBufferOSS(Packet,Length)
50 Пустое тело функции.
```

<a id="sym-555584"></a>

## operator >>

Plugins/Online/OnlineSubsystemSteam/Source/Private/NboSerializerSteam.h, строка 56 · function

```
FNboSerializeFromBufferSteam & operator >>(FNboSerializeFromBufferSteam & Ar,FOnlineSessionInfoSteam & SessionInfo)
```

Границы Ctags · строки 56–68

```
58 Вызывает check(SessionInfo.HostAddr.IsValid())
61 Операция — Ar >> *SessionInfo.HostAddr
63 Объявляет — uint64 SessionId;
64 Операция — Ar >> SessionId
65 Записывает в SessionInfo.SessionId значение FUniqueNetIdSteam::Create(SessionId)
67 Возвращает Ar
```

<a id="sym-555585"></a>

## FOnlineAchievementsSteam::FOnlineAchievementsSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAchievementsInterfaceSteam.cpp, строка 8 · function

```
FOnlineAchievementsSteam::FOnlineAchievementsSteam(class FOnlineSubsystemSteam * InSubsystem)
```

AST · строки 8–18

```
9 Инициализирует — : SteamSubsystem(InSubsystem)
11 Вызывает check(SteamSubsystem)
14 Записывает в StatsInt значение SteamSubsystem->GetInternalLeaderboardsInterface()
15 Вызывает check(StatsInt)
17 Записывает в bHaveConfiguredAchievements значение ReadAchievementsFromConfig()
```

<a id="sym-555586"></a>

## FOnlineAchievementsSteam::ReadAchievementsFromConfig

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAchievementsInterfaceSteam.cpp, строка 20 · function

```
bool FOnlineAchievementsSteam::ReadAchievementsFromConfig()
```

AST · строки 20–29

```
22 Если (Achievements.Num() > 0)
24   Возвращает true
27 Объявляет — FSteamAchievementsConfig Config;
28 Возвращает Config.ReadAchievements(Achievements)
```

<a id="sym-555587"></a>

## FOnlineAchievementsSteam::WriteAchievements

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAchievementsInterfaceSteam.cpp, строка 31 · function

```
void FOnlineAchievementsSteam::WriteAchievements(const FUniqueNetId & PlayerId,FOnlineAchievementsWriteRef & WriteObject,const FOnAchievementsWrittenDelegate & Delegate)
```

AST с фрагментами · строки 31–102

```
33 Если (!bHaveConfiguredAchievements)
36   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("Steam achievements have not been configured in .ini"))
38   Записывает в WriteObject->WriteState значение EOnlineAsyncTaskState::Failed
39   Вызывает Delegate.ExecuteIfBound(PlayerId, false)
40   Завершает вызов без значения
43 Объявляет — const FUniqueNetIdSteam& SteamId = FUniqueNetIdSteam::Cast(PlayerId);
44 Объявляет — const CSteamID CSID = SteamId;
46 Если (SteamUser() == NULL || SteamUser()->GetSteamID() != CSID)
49   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("Cannot report Steam achievements for non-local player %s"), *PlayerId.ToString())
51   Записывает в WriteObject->WriteState значение EOnlineAsyncTaskState::Failed
52   Вызывает Delegate.ExecuteIfBound(PlayerId, false)
53   Завершает вызов без значения
56 Объявляет — const TArray<FOnlineAchievement> * PlayerAch = PlayerAchievements.Find(SteamId.AsShared());
57 Если (NULL == PlayerAch)
60   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("Steam achievements have not been read for player %s"), *PlayerId.ToString())
62   Записывает в WriteObject->WriteState значение EOnlineAsyncTaskState::Failed
63   Вызывает Delegate.ExecuteIfBound(PlayerId, false)
64   Завершает вызов без значения
67 Объявляет — const int32 AchNum = PlayerAch->Num();
68 Цикл — for (FStatPropertyArray::TConstIterator It(WriteObject->Properties); It; ++It)
70   Объявляет — const FString AchievementId = It.Key();
71   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Verbose, TEXT("WriteObject AchievementId: '%s'"), *AchievementId)
72   Цикл — for (int32 AchIdx = 0; AchIdx < AchNum; ++AchIdx)
74     Если ((*PlayerAch)[ AchIdx ].Id == AchievementId)
77       Ветка препроцессора — #if !UE_BUILD_SHIPPING
78         Объявляет — float Value = 0.0f;
79         Вызывает It.Value().GetValue(Value)
80         Если (Value <= 0.0f)
82           Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Verbose, TEXT("Resetting achievement '%s'"), *AchievementId)
83           Вызывает SteamUserStats()->ClearAchievement(TCHAR_TO_UTF8(*AchievementId))
85         Иначе
87           Операция — #endif // !UE_BUILD_SHIPPING
89           Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Verbose, TEXT("Setting achievement '%s'"), *AchievementId)
90           Вызывает SteamUserStats()->SetAchievement(TCHAR_TO_UTF8(*AchievementId))
92           Ветка препроцессора — #if !UE_BUILD_SHIPPING
96       Выходит из ближайшего цикла или switch — break;
101 Вызывает StatsInt->WriteAchievementsInternal(SteamId, WriteObject, Delegate)
```

<a id="sym-555588"></a>

## FOnlineAchievementsSteam::OnWriteAchievementsComplete

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAchievementsInterfaceSteam.cpp, строка 104 · function

```
void FOnlineAchievementsSteam::OnWriteAchievementsComplete(const FUniqueNetIdSteam & PlayerId,bool bWasSuccessful,FOnlineAchievementsWritePtr & WriteObject,const FOnAchievementsWrittenDelegate & Delegate)
```

AST · строки 104–136

```
107 Вызывает check(WriteObject.IsValid())
110 Если (bWasSuccessful)
112   Объявляет — TArray<FOnlineAchievement> * PlayerAch = PlayerAchievements.Find(PlayerId.AsShared());
113   Вызывает check(PlayerAch)
114   Если (NULL != PlayerAch && WriteObject.IsValid())
117     Объявляет — const int32 AchNum = PlayerAch->Num();
118     Цикл — for (FStatPropertyArray::TConstIterator It(WriteObject->Properties); It; ++It)
120       Объявляет — const FString AchievementId = It.Key();
121       Цикл — for (int32 AchIdx = 0; AchIdx < AchNum; ++AchIdx)
123         Если ((*PlayerAch)[ AchIdx ].Id == AchievementId)
126           Записывает в (*PlayerAch)[ AchIdx ].Progress значение 100.0
127           Вызывает TriggerOnAchievementUnlockedDelegates(PlayerId, (*PlayerAch)[ AchIdx ].Id)
128           Выходит из ближайшего цикла или switch — break;
135 Вызывает Delegate.ExecuteIfBound(PlayerId, bWasSuccessful)
```

<a id="sym-555589"></a>

## FOnlineAchievementsSteam::QueryAchievements

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAchievementsInterfaceSteam.cpp, строка 138 · function

```
void FOnlineAchievementsSteam::QueryAchievements(const FUniqueNetId & PlayerId,const FOnQueryAchievementsCompleteDelegate & Delegate)
```

AST · строки 138–151

```
140 Если (!bHaveConfiguredAchievements)
143   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("Steam achievements have not been configured in .ini"))
145   Вызывает Delegate.ExecuteIfBound( PlayerId, false )
146   Завершает вызов без значения
150 Вызывает StatsInt->QueryAchievementsInternal( FUniqueNetIdSteam::Cast(PlayerId), Delegate )
```

<a id="sym-555590"></a>

## FOnlineAchievementsSteam::QueryAchievementDescriptions

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAchievementsInterfaceSteam.cpp, строка 153 · function

```
void FOnlineAchievementsSteam::QueryAchievementDescriptions(const FUniqueNetId & PlayerId,const FOnQueryAchievementsCompleteDelegate & Delegate)
```

AST · строки 153–166

```
155 Если (!bHaveConfiguredAchievements)
158   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("Steam achievements have not been configured in .ini"))
160   Вызывает Delegate.ExecuteIfBound( PlayerId, false )
161   Завершает вызов без значения
165 Вызывает StatsInt->QueryAchievementsInternal( FUniqueNetIdSteam::Cast(PlayerId), Delegate )
```

<a id="sym-555591"></a>

## FOnlineAchievementsSteam::UpdateAchievementsForUser

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAchievementsInterfaceSteam.cpp, строка 176 · function

```
void FOnlineAchievementsSteam::UpdateAchievementsForUser(const FUniqueNetIdSteam & PlayerId,bool bReadSuccessfully)
```

AST · строки 176–222

```
179 Вызывает check(bHaveConfiguredAchievements)
181 Объявляет — ISteamUserStats* SteamUserStatsPtr = SteamUserStats();
182 Вызывает check(SteamUserStatsPtr)
183 Объявляет — CSteamID SteamUserId = PlayerId;
186 Объявляет — TArray<FOnlineAchievement> AchievementsForPlayer;
187 Объявляет — const int32 AchNum = Achievements.Num();
189 Цикл — for (int32 AchIdx = 0; AchIdx < AchNum; ++AchIdx)
192   Объявляет — bool bUnlocked;
193   Объявляет — uint32 UnlockUnixTime;
194   Если (!SteamUserStatsPtr->GetAchievementAndUnlockTime(TCHAR_TO_UTF8(*Achievements[AchIdx].Id), &bUnlocked, &UnlockUnixTime))
196     Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("GetAchievementAndUnlockTime() failed for achievement '%s'"), *Achievements[AchIdx].Id)
198     Переходит к следующей итерации — continue;
201   Объявляет — FOnlineAchievementSteam NewAch = Achievements[ AchIdx ];
202   Записывает в NewAch.bReadFromSteam значение true
203   Записывает в NewAch.Progress значение bUnlocked ? 100.0 : 0.0
205   Записывает в NewAch.UnlockTime значение FDateTime::FromUnixTimestamp(UnlockUnixTime)
207   Записывает в NewAch.Title значение FText::FromString( UTF8_TO_TCHAR( SteamUserStatsPtr->GetAchievementDisplayAttribute(TCHAR_TO_UTF8(*Achievements[AchIdx].Id), "name") ) )
208   Записывает в NewAch.LockedDesc значение FText::FromString( UTF8_TO_TCHAR( SteamUserStatsPtr->GetAchievementDisplayAttribute(TCHAR_TO_UTF8(*Achievements[AchIdx].Id), "desc") ) )
209   Записывает в NewAch.UnlockedDesc значение NewAch.LockedDesc
211   Записывает в NewAch.bIsHidden значение FCString::Atoi( UTF8_TO_TCHAR( SteamUserStatsPtr->GetAchievementDisplayAttribute(TCHAR_TO_UTF8(*Achievements[AchIdx].Id), "hidden") ) ) != 0
213   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Verbose, TEXT("Read achievement %d: %s"), AchIdx, *NewAch.ToDebugString())
214   Вызывает AchievementsForPlayer.Add( NewAch )
217   Вызывает AchievementDescriptions.Add(NewAch.Id, NewAch)
221 Вызывает PlayerAchievements.Add(PlayerId.AsShared(), AchievementsForPlayer)
```

<a id="sym-555592"></a>

## FOnlineAchievementsSteam::GetCachedAchievement

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAchievementsInterfaceSteam.cpp, строка 224 · function

```
EOnlineCachedResult::Type FOnlineAchievementsSteam::GetCachedAchievement(const FUniqueNetId & PlayerId,const FString & AchievementId,FOnlineAchievement & OutAchievement)
```

AST · строки 224–254

```
226 Если (!bHaveConfiguredAchievements)
229   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("Steam achievements have not been configured in .ini"))
230   Возвращает EOnlineCachedResult::NotFound
233 Объявляет — const TArray<FOnlineAchievement> * PlayerAch = PlayerAchievements.Find(PlayerId.AsShared());
234 Если (NULL == PlayerAch)
237   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("Steam achievements have not been read for player %s"), *PlayerId.ToString())
238   Возвращает EOnlineCachedResult::NotFound
241 Объявляет — const int32 AchNum = PlayerAch->Num();
242 Цикл — for (int32 AchIdx = 0; AchIdx < AchNum; ++AchIdx)
244   Если ((*PlayerAch)[ AchIdx ].Id == AchievementId)
246     Записывает в OutAchievement значение (*PlayerAch)[ AchIdx ]
247     Возвращает EOnlineCachedResult::Success
252 Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("Could not find Steam achievement '%s' for player %s"), *AchievementId, *PlayerId.ToString())
253 Возвращает EOnlineCachedResult::NotFound
```

<a id="sym-555593"></a>

## FOnlineAchievementsSteam::GetCachedAchievements

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAchievementsInterfaceSteam.cpp, строка 256 · function

```
EOnlineCachedResult::Type FOnlineAchievementsSteam::GetCachedAchievements(const FUniqueNetId & PlayerId,TArray<FOnlineAchievement> & OutAchievements)
```

AST · строки 256–275

```
258 Если (!bHaveConfiguredAchievements)
261   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("Steam achievements have not been configured in .ini"))
262   Возвращает EOnlineCachedResult::NotFound
265 Объявляет — const TArray<FOnlineAchievement> * PlayerAch = PlayerAchievements.Find(PlayerId.AsShared());
266 Если (NULL == PlayerAch)
269   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("Steam achievements have not been read for player %s"), *PlayerId.ToString())
270   Возвращает EOnlineCachedResult::NotFound
273 Записывает в OutAchievements значение *PlayerAch
274 Возвращает EOnlineCachedResult::Success
```

<a id="sym-555594"></a>

## FOnlineAchievementsSteam::GetCachedAchievementDescription

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAchievementsInterfaceSteam.cpp, строка 277 · function

```
EOnlineCachedResult::Type FOnlineAchievementsSteam::GetCachedAchievementDescription(const FString & AchievementId,FOnlineAchievementDesc & OutAchievementDesc)
```

AST · строки 277–303

```
279 Если (!bHaveConfiguredAchievements)
282   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("Steam achievements have not been configured in .ini"))
283   Возвращает EOnlineCachedResult::NotFound
286 Если (AchievementDescriptions.Num() == 0 )
289   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("Descriptions have not been read"))
290   Возвращает EOnlineCachedResult::NotFound
293 Объявляет — FOnlineAchievementDesc * AchDesc = AchievementDescriptions.Find(AchievementId);
294 Если (NULL == AchDesc)
297   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("Achievement '%s' does not have a description"), *AchievementId)
298   Возвращает EOnlineCachedResult::NotFound
301 Записывает в OutAchievementDesc значение *AchDesc
302 Возвращает EOnlineCachedResult::Success
```

<a id="sym-555595"></a>

## FOnlineAchievementsSteam::ResetAchievements

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAchievementsInterfaceSteam.cpp, строка 306 · function

```
bool FOnlineAchievementsSteam::ResetAchievements(const FUniqueNetId & PlayerId)
```

AST · строки 306–341

```
308 Если (!bHaveConfiguredAchievements)
311   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("Steam achievements have not been configured in .ini"))
312   Возвращает false
315 Объявляет — const FUniqueNetIdSteam& SteamId = FUniqueNetIdSteam::Cast(PlayerId);
317 Если (SteamUser() == NULL || SteamUser()->GetSteamID() != SteamId)
320   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("Cannot clear Steam achievements for non-local player %s"), *PlayerId.ToString())
321   Возвращает false
324 Объявляет — const TArray<FOnlineAchievement> * PlayerAch = PlayerAchievements.Find(SteamId.AsShared());
325 Если (NULL == PlayerAch)
328   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("Steam achievements have not been read for player %s"), *PlayerId.ToString())
329   Возвращает false
332 Объявляет — const int32 AchNum = PlayerAch->Num();
333 Цикл — for (int32 AchIdx = 0; AchIdx < AchNum; ++AchIdx)
335   Вызывает SteamUserStats()->ClearAchievement(TCHAR_TO_UTF8(*(*PlayerAch)[ AchIdx ].Id))
339 Вызывает StatsInt->FlushLeaderboards(FName(TEXT("UNUSED")))
340 Возвращает true
```

<a id="sym-555596"></a>

## FOnlineAchievementsSteam::FOnlineAchievementSteam::ToDebugString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAchievementsInterfaceSteam.h, строка 25 · function

```
FString FOnlineAchievementsSteam::FOnlineAchievementSteam::ToDebugString() const
```

AST · строки 25–32

```
27 Возвращает FString::Printf( TEXT("Achievement:{%s},  Description:{%s}, bReadFromSteam=%s"), *FOnlineAchievement::ToDebugString(), *FOnlineAchievementDesc::ToDebugString(), bReadFromSteam ? TEXT("true") : TEXT("false") )
```

<a id="sym-555597"></a>

## FOnlineAchievementsSteam::FSteamAchievementsConfig::FSteamAchievementsConfig

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAchievementsInterfaceSteam.h, строка 44 · function

```
FOnlineAchievementsSteam::FSteamAchievementsConfig::FSteamAchievementsConfig()
```

AST · строки 44–48

```
45 Инициализирует — : IniName(GEngineIni) , SectionName(TEXT("OnlineSubsystemSteam"))
47 Пустое тело функции.
```

<a id="sym-555598"></a>

## FOnlineAchievementsSteam::FSteamAchievementsConfig::GetKey

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAchievementsInterfaceSteam.h, строка 51 · function

```
FString FOnlineAchievementsSteam::FSteamAchievementsConfig::GetKey(const FString & KeyName)
```

AST · строки 51–59

```
53 Объявляет — FString Result;
54 Если (!GConfig->GetString(*SectionName, *KeyName, Result, IniName))
56   Возвращает TEXT("")
58 Возвращает Result
```

<a id="sym-555599"></a>

## FOnlineAchievementsSteam::FSteamAchievementsConfig::ReadAchievements

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAchievementsInterfaceSteam.h, строка 61 · function

```
bool FOnlineAchievementsSteam::FSteamAchievementsConfig::ReadAchievements(TArray<FOnlineAchievementSteam> & OutArray)
```

AST · строки 61–83

```
63 Вызывает OutArray.Empty()
64 Объявляет — int NumAchievements = 0;
66 Цикл — for(;;++NumAchievements)
68   Объявляет — FString Id = GetKey(FString::Printf(TEXT("Achievement_%d_Id"), NumAchievements));
69   Если (Id.IsEmpty())
71     Выходит из ближайшего цикла или switch — break;
74   Объявляет — FOnlineAchievementSteam NewAch;
75   Записывает в NewAch.Id значение Id
76   Записывает в NewAch.Progress значение 0.0
77   Записывает в NewAch.bReadFromSteam значение false
79   Вызывает OutArray.Add(NewAch)
82 Возвращает NumAchievements > 0
```

<a id="sym-555600"></a>

## FOnlineAchievementsSteam::FOnlineAchievementsSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAchievementsInterfaceSteam.h, строка 99 · function

```
FOnlineAchievementsSteam::FOnlineAchievementsSteam()
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-555601"></a>

## FOnlineAchievementsSteam::ReadAchievementsFromConfig

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAchievementsInterfaceSteam.h, строка 114 · prototype

```
bool FOnlineAchievementsSteam::ReadAchievementsFromConfig()
```

[Разбор связанной реализации](symbols-0556.md#sym-555586)

Комментарий исходника

```
Initializes achievements from config. Returns true if there is at least one achievement
```

<a id="sym-555602"></a>

## FOnlineAchievementsSteam::OnWriteAchievementsComplete

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAchievementsInterfaceSteam.h, строка 136 · prototype

```
void FOnlineAchievementsSteam::OnWriteAchievementsComplete(const FUniqueNetIdSteam & PlayerId,bool bWasSuccessful,FOnlineAchievementsWritePtr & WriteObject,const FOnAchievementsWrittenDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0556.md#sym-555588)

Комментарий исходника

```
** INTERNAL **
Called by an async task after completing an achievement write. Used to conditionally unlock achievements in case the write was successful.

@param PlayerId - id of a player we were making read for
@param bWasSuccessful - whether the read completed successfully
@param WriteObject - achievements we have been writing (unlocking)
@param Delegate - delegate back to the game code indicating the write is completed
```

<a id="sym-555603"></a>

## FOnlineAchievementsSteam::WriteAchievements

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAchievementsInterfaceSteam.h, строка 141 · prototype

```
void FOnlineAchievementsSteam::WriteAchievements(const FUniqueNetId & PlayerId,FOnlineAchievementsWriteRef & WriteObject,const FOnAchievementsWrittenDelegate & Delegate=FOnAchievementsWrittenDelegate ())
```

[Разбор связанной реализации](symbols-0556.md#sym-555587)

Комментарий исходника

```
~ Begin IOnlineAchievements Interface
```

<a id="sym-555604"></a>

## FOnlineAchievementsSteam::QueryAchievements

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAchievementsInterfaceSteam.h, строка 142 · prototype

```
void FOnlineAchievementsSteam::QueryAchievements(const FUniqueNetId & PlayerId,const FOnQueryAchievementsCompleteDelegate & Delegate=FOnQueryAchievementsCompleteDelegate ())
```

[Разбор связанной реализации](symbols-0556.md#sym-555589)

<a id="sym-555605"></a>

## FOnlineAchievementsSteam::QueryAchievementDescriptions

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAchievementsInterfaceSteam.h, строка 143 · prototype

```
void FOnlineAchievementsSteam::QueryAchievementDescriptions(const FUniqueNetId & PlayerId,const FOnQueryAchievementsCompleteDelegate & Delegate=FOnQueryAchievementsCompleteDelegate ())
```

[Разбор связанной реализации](symbols-0556.md#sym-555590)

<a id="sym-555606"></a>

## FOnlineAchievementsSteam::GetCachedAchievement

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAchievementsInterfaceSteam.h, строка 144 · prototype

```
EOnlineCachedResult::Type FOnlineAchievementsSteam::GetCachedAchievement(const FUniqueNetId & PlayerId,const FString & AchievementId,FOnlineAchievement & OutAchievement)
```

[Разбор связанной реализации](symbols-0556.md#sym-555592)

<a id="sym-555607"></a>

## FOnlineAchievementsSteam::GetCachedAchievements

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAchievementsInterfaceSteam.h, строка 145 · prototype

```
EOnlineCachedResult::Type FOnlineAchievementsSteam::GetCachedAchievements(const FUniqueNetId & PlayerId,TArray<FOnlineAchievement> & OutAchievements)
```

[Разбор связанной реализации](symbols-0556.md#sym-555593)

<a id="sym-555608"></a>

## FOnlineAchievementsSteam::GetCachedAchievementDescription

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAchievementsInterfaceSteam.h, строка 146 · prototype

```
EOnlineCachedResult::Type FOnlineAchievementsSteam::GetCachedAchievementDescription(const FString & AchievementId,FOnlineAchievementDesc & OutAchievementDesc)
```

[Разбор связанной реализации](symbols-0556.md#sym-555594)

<a id="sym-555609"></a>

## FOnlineAchievementsSteam::ResetAchievements

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAchievementsInterfaceSteam.h, строка 148 · prototype

```
bool FOnlineAchievementsSteam::ResetAchievements(const FUniqueNetId & PlayerId)
```

[Разбор связанной реализации](symbols-0556.md#sym-555595)

<a id="sym-555610"></a>

## FOnlineAchievementsSteam::FOnlineAchievementsSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAchievementsInterfaceSteam.h, строка 157 · prototype

```
FOnlineAchievementsSteam::FOnlineAchievementsSteam(class FOnlineSubsystemSteam * InSubsystem)
```

[Разбор связанной реализации](symbols-0556.md#sym-555585)

Комментарий исходника

```
Constructor

@param InSubsystem - A reference to the owning subsystem
```

<a id="sym-555611"></a>

## FOnlineAchievementsSteam::~FOnlineAchievementsSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAchievementsInterfaceSteam.h, строка 163 · function

```
FOnlineAchievementsSteam::~FOnlineAchievementsSteam()
```

AST · строки 163–163

```
163 Пустое тело функции.
```

<a id="sym-555612"></a>

## FOnlineAsyncTaskManagerSteam::OnlineTick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 12 · function

```
void FOnlineAsyncTaskManagerSteam::OnlineTick()
```

AST · строки 12–26

```
14 Вызывает check(SteamSubsystem)
15 Вызывает check(FPlatformTLS::GetCurrentThreadId() == OnlineThreadId)
17 Если (SteamSubsystem->IsSteamClientAvailable())
19   Вызывает SteamAPI_RunCallbacks()
22 Если (SteamSubsystem->IsSteamServerAvailable())
24   Вызывает SteamGameServer_RunCallbacks()
```

<a id="sym-555613"></a>

## FOnlineAsyncTaskManagerSteam::OnInviteAccepted

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 33 · function

```
void FOnlineAsyncTaskManagerSteam::OnInviteAccepted(GameRichPresenceJoinRequested_t * CallbackData)
```

AST · строки 33–39

```
35 Объявляет — FOnlineAsyncEventSteamInviteAccepted* NewEvent = new FOnlineAsyncEventSteamInviteAccepted(SteamSubsystem, *FUniqueNetIdSteam::Create(CallbackData->m_steamIDFriend), UTF8_TO_TCHAR(CallbackData->m_rgchConnect));
37 Вызывает UE_LOG_ONLINE(Verbose, TEXT("%s"), *NewEvent->ToString())
38 Вызывает AddToOutQueue(NewEvent)
```

<a id="sym-555614"></a>

## FOnlineAsyncTaskManagerSteam::OnLobbyInviteAccepted

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 46 · function

```
void FOnlineAsyncTaskManagerSteam::OnLobbyInviteAccepted(GameLobbyJoinRequested_t * CallbackData)
```

AST · строки 46–69

```
48 Если (CallbackData->m_steamIDLobby.IsLobby())
50   Объявляет — const FUniqueNetIdSteamRef LobbyId = FUniqueNetIdSteam::Create(CallbackData->m_steamIDLobby);
52   Объявляет — FOnlineSessionSteamPtr SessionInt = StaticCastSharedPtr<FOnlineSessionSteam>(SteamSubsystem->GetSessionInterface());
53   Если (SessionInt.IsValid() && !SessionInt->IsMemberOfLobby(*LobbyId))
55     Объявляет — FOnlineAsyncEventSteamLobbyInviteAccepted* NewEvent = new FOnlineAsyncEventSteamLobbyInviteAccepted(SteamSubsystem, *FUniqueNetIdSteam::Create(CallbackData->m_steamIDFriend), *LobbyId);
57     Вызывает UE_LOG_ONLINE(Verbose, TEXT("%s"), *NewEvent->ToString())
58     Вызывает AddToOutQueue(NewEvent)
60   Иначе
62     Вызывает UE_LOG_ONLINE(Warning, TEXT("Attempting to accept invite to lobby user is already in, ignoring."))
65 Иначе
67   Вызывает UE_LOG_ONLINE(Warning, TEXT("OnLobbyInviteAccepted: Invalid LobbyId received."))
```

<a id="sym-555615"></a>

## FOnlineAsyncEventSteamLobbyEnter::FOnlineAsyncEventSteamLobbyEnter

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 82 · function

```
FOnlineAsyncEventSteamLobbyEnter::FOnlineAsyncEventSteamLobbyEnter()
```

AST · строки 82–86

```
82 Инициализирует — : FOnlineAsyncEvent(NULL)
85 Вызывает FMemory::Memzero(CallbackResults)
```

<a id="sym-555616"></a>

## FOnlineAsyncEventSteamLobbyEnter::FOnlineAsyncEventSteamLobbyEnter

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 90 · function

```
FOnlineAsyncEventSteamLobbyEnter::FOnlineAsyncEventSteamLobbyEnter(FOnlineSubsystemSteam * InSubsystem,const LobbyEnter_t & InResults)
```

AST · строки 90–94

```
90 Инициализирует — : FOnlineAsyncEvent(InSubsystem), CallbackResults(InResults)
93 Пустое тело функции.
```

<a id="sym-555617"></a>

## FOnlineAsyncEventSteamLobbyEnter::~FOnlineAsyncEventSteamLobbyEnter

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 96 · function

```
FOnlineAsyncEventSteamLobbyEnter::~FOnlineAsyncEventSteamLobbyEnter()
```

AST · строки 96–98

```
97 Пустое тело функции.
```

<a id="sym-555618"></a>

## FOnlineAsyncEventSteamLobbyEnter::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 103 · function

```
FString FOnlineAsyncEventSteamLobbyEnter::ToString() const
```

AST · строки 103–108

```
105 Возвращает FString::Printf(TEXT("FOnlineAsyncEventSteamLobbyEnter LobbyId: %s Result: %s"), *FUniqueNetIdSteam::ToDebugString(CSteamID(CallbackResults.m_ulSteamIDLobby)), *SteamChatRoomEnterResponseString((EChatRoomEnterResponse)CallbackResults.m_EChatRoomEnterResponse))
```

<a id="sym-555619"></a>

## FOnlineAsyncEventSteamLobbyEnter::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 114 · function

```
void FOnlineAsyncEventSteamLobbyEnter::Finalize()
```

AST · строки 114–126

```
116 Объявляет — FOnlineSessionSteamPtr SessionInt = StaticCastSharedPtr<FOnlineSessionSteam>(Subsystem->GetSessionInterface());
117 Если (SessionInt.IsValid())
119   Объявляет — const FUniqueNetIdSteamRef LobbyId = FUniqueNetIdSteam::Create(CallbackResults.m_ulSteamIDLobby);
120   Объявляет — const FNamedOnlineSession* Session = SessionInt->GetNamedSessionFromLobbyId(*LobbyId);
121   Если (!Session)
123     Вызывает UE_LOG_ONLINE(Warning, TEXT("Entered lobby %s, but not found in sessions list"), *LobbyId->ToDebugString())
```

<a id="sym-555620"></a>

## FOnlineAsyncTaskManagerSteam::OnLobbyEnter

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 134 · function

```
void FOnlineAsyncTaskManagerSteam::OnLobbyEnter(LobbyEnter_t * CallbackData)
```

AST · строки 134–143

```
137 Если (SteamMatchmaking()->GetLobbyOwner(CallbackData->m_ulSteamIDLobby) != SteamUser()->GetSteamID())
139   Объявляет — FOnlineAsyncEventSteamLobbyEnter* NewEvent = new FOnlineAsyncEventSteamLobbyEnter(SteamSubsystem, *CallbackData);
140   Вызывает UE_LOG_ONLINE(Verbose, TEXT("%s"), *NewEvent->ToString())
141   Вызывает AddToOutQueue(NewEvent)
```

<a id="sym-555621"></a>

## FOnlineAsyncEventSteamLobbyChatUpdate::FOnlineAsyncEventSteamLobbyChatUpdate

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 156 · function

```
FOnlineAsyncEventSteamLobbyChatUpdate::FOnlineAsyncEventSteamLobbyChatUpdate()
```

AST · строки 156–160

```
156 Инициализирует — : FOnlineAsyncEvent(NULL)
159 Вызывает FMemory::Memzero(CallbackResults)
```

<a id="sym-555622"></a>

## FOnlineAsyncEventSteamLobbyChatUpdate::FOnlineAsyncEventSteamLobbyChatUpdate

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 164 · function

```
FOnlineAsyncEventSteamLobbyChatUpdate::FOnlineAsyncEventSteamLobbyChatUpdate(FOnlineSubsystemSteam * InSubsystem,const LobbyChatUpdate_t & InResults)
```

AST · строки 164–168

```
164 Инициализирует — : FOnlineAsyncEvent(InSubsystem), CallbackResults(InResults)
167 Пустое тело функции.
```

<a id="sym-555623"></a>

## FOnlineAsyncEventSteamLobbyChatUpdate::~FOnlineAsyncEventSteamLobbyChatUpdate

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 170 · function

```
FOnlineAsyncEventSteamLobbyChatUpdate::~FOnlineAsyncEventSteamLobbyChatUpdate()
```

AST · строки 170–172

```
171 Пустое тело функции.
```

<a id="sym-555624"></a>

## FOnlineAsyncEventSteamLobbyChatUpdate::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 177 · function

```
FString FOnlineAsyncEventSteamLobbyChatUpdate::ToString() const
```

AST · строки 177–183

```
179 Возвращает FString::Printf(TEXT("FOnlineAsyncEventSteamLobbyChatUpdate User: %s Instigator: %s Result: %s"), *FUniqueNetIdSteam::ToDebugString(CSteamID(CallbackResults.m_ulSteamIDUserChanged)), *FUniqueNetIdSteam::ToDebugString(CSteamID(CallbackResults.m_ulSteamIDMakingChange)), *SteamChatMemberStateChangeString((EChatMemberStateChange)CallbackResults.m_rgfChatMemberStateChange))
```

<a id="sym-555625"></a>

## FOnlineAsyncEventSteamLobbyChatUpdate::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 189 · function

```
void FOnlineAsyncEventSteamLobbyChatUpdate::Finalize()
```

AST · строки 189–210

```
191 Объявляет — FOnlineSessionSteamPtr SessionInt = StaticCastSharedPtr<FOnlineSessionSteam>(Subsystem->GetSessionInterface());
192 Если (SessionInt.IsValid())
194   Объявляет — FUniqueNetIdSteamRef LobbyId = FUniqueNetIdSteam::Create(CallbackResults.m_ulSteamIDLobby);
196   Объявляет — FNamedOnlineSession* Session = SessionInt->GetNamedSessionFromLobbyId(*LobbyId);
197   Если (Session)
200     Если (!FillMembersFromLobbyData(*LobbyId, *Session))
202       Вызывает UE_LOG_ONLINE(Warning, TEXT("Failed to parse session %s member update %s"), *Session->SessionName.ToString(), *LobbyId->ToDebugString())
205   Иначе
207     Вызывает UE_LOG_ONLINE(Warning, TEXT("Received lobby chat update %s, but not found in sessions list"), *LobbyId->ToDebugString())
```

<a id="sym-555626"></a>

## FOnlineAsyncTaskManagerSteam::OnLobbyChatUpdate

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 218 · function

```
void FOnlineAsyncTaskManagerSteam::OnLobbyChatUpdate(LobbyChatUpdate_t * CallbackData)
```

AST · строки 218–223

```
220 Объявляет — FOnlineAsyncEventSteamLobbyChatUpdate* NewEvent = new FOnlineAsyncEventSteamLobbyChatUpdate(SteamSubsystem, *CallbackData);
221 Вызывает UE_LOG_ONLINE(Verbose, TEXT("%s"), *NewEvent->ToString())
222 Вызывает AddToOutQueue(NewEvent)
```

<a id="sym-555627"></a>

## FOnlineAsyncEventSteamLobbyUpdate::FOnlineAsyncEventSteamLobbyUpdate

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 235 · prototype

```
FOnlineAsyncEventSteamLobbyUpdate::FOnlineAsyncEventSteamLobbyUpdate()
```

Явное объявление · строки 235–235

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-555628"></a>

## FOnlineAsyncEventSteamLobbyUpdate::FOnlineAsyncEventSteamLobbyUpdate

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 238 · function

```
FOnlineAsyncEventSteamLobbyUpdate::FOnlineAsyncEventSteamLobbyUpdate(FOnlineSubsystemSteam * InSubsystem,const FUniqueNetIdSteam & InLobbyId)
```

AST · строки 238–242

```
238 Инициализирует — : FOnlineAsyncEvent(InSubsystem), LobbyId(InLobbyId.AsShared())
241 Пустое тело функции.
```

<a id="sym-555629"></a>

## FOnlineAsyncEventSteamLobbyUpdate::~FOnlineAsyncEventSteamLobbyUpdate

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 244 · function

```
FOnlineAsyncEventSteamLobbyUpdate::~FOnlineAsyncEventSteamLobbyUpdate()
```

AST · строки 244–246

```
245 Пустое тело функции.
```

<a id="sym-555630"></a>

## FOnlineAsyncEventSteamLobbyUpdate::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 251 · function

```
FString FOnlineAsyncEventSteamLobbyUpdate::ToString() const
```

AST · строки 251–254

```
253 Возвращает FString::Printf(TEXT("FOnlineAsyncEventSteamLobbyUpdate LobbyId: %s"), *LobbyId->ToDebugString())
```

<a id="sym-555631"></a>

## FOnlineAsyncEventSteamLobbyUpdate::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 260 · function

```
void FOnlineAsyncEventSteamLobbyUpdate::Finalize()
```

AST · строки 260–289

```
262 Вызывает FOnlineAsyncEvent::Finalize()
265 Объявляет — FOnlineSessionSteamPtr SessionInt = StaticCastSharedPtr<FOnlineSessionSteam>(Subsystem->GetSessionInterface());
266 Если (SessionInt.IsValid() && SessionInt->CurrentSessionSearch.IsValid() && SessionInt->CurrentSessionSearch->SearchState == EOnlineAsyncTaskState::InProgress)
269   Вызывает SessionInt->PendingSearchLobbyIds.AddUnique(LobbyId)
271 Иначе
274   Объявляет — FNamedOnlineSession* Session = SessionInt->GetNamedSessionFromLobbyId(*LobbyId);
275   Если (Session)
278     Если (!FillSessionFromLobbyData(Subsystem, *LobbyId, *Session) || !FillMembersFromLobbyData(*LobbyId, *Session))
281       Вызывает UE_LOG_ONLINE(Warning, TEXT("Failed to parse session %s lobby update %s"), *Session->SessionName.ToString(), *LobbyId->ToDebugString())
284   Иначе
286     Вызывает UE_LOG_ONLINE(Warning, TEXT("Received lobby update %s, but not found in sessions list"), *LobbyId->ToDebugString())
```

<a id="sym-555632"></a>

## FOnlineAsyncTaskManagerSteam::OnLobbyDataUpdate

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 298 · function

```
void FOnlineAsyncTaskManagerSteam::OnLobbyDataUpdate(LobbyDataUpdate_t * CallbackData)
```

AST · строки 298–329

```
301 Если (CallbackData->m_ulSteamIDLobby == CallbackData->m_ulSteamIDMember)
303   Если (!CallbackData->m_bSuccess)
307     Вызывает UE_LOG_ONLINE(Verbose, TEXT("Lobby %s is no longer available."), *FUniqueNetIdSteam::ToDebugString(CallbackData->m_ulSteamIDLobby))
310   Объявляет — ISteamMatchmaking* SteamMatchmakingPtr = SteamMatchmaking();
311   Вызывает check(SteamMatchmakingPtr)
314   Если (SteamMatchmakingPtr->GetLobbyOwner(CallbackData->m_ulSteamIDLobby) != SteamUser()->GetSteamID())
316     Объявляет — FOnlineAsyncEventSteamLobbyUpdate* NewEvent = new FOnlineAsyncEventSteamLobbyUpdate(SteamSubsystem, *FUniqueNetIdSteam::Create(CallbackData->m_ulSteamIDLobby));
317     Вызывает UE_LOG_ONLINE(Verbose, TEXT("%s"), *NewEvent->ToString())
318     Вызывает AddToOutQueue(NewEvent)
321 Иначе
```

<a id="sym-555633"></a>

## FOnlineAsyncEventSteamStatsReceived::FOnlineAsyncEventSteamStatsReceived

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 345 · prototype

```
FOnlineAsyncEventSteamStatsReceived::FOnlineAsyncEventSteamStatsReceived()
```

Явное объявление · строки 345–345

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-555634"></a>

## FOnlineAsyncEventSteamStatsReceived::FOnlineAsyncEventSteamStatsReceived

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 348 · function

```
FOnlineAsyncEventSteamStatsReceived::FOnlineAsyncEventSteamStatsReceived(FOnlineSubsystemSteam * InSubsystem,const FUniqueNetIdSteam & InUserId,EResult InResult)
```

AST · строки 348–353

```
348 Инициализирует — : FOnlineAsyncEvent(InSubsystem), UserId(InUserId.AsShared()), StatsReceivedResult(InResult)
352 Пустое тело функции.
```

<a id="sym-555635"></a>

## FOnlineAsyncEventSteamStatsReceived::~FOnlineAsyncEventSteamStatsReceived

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 355 · function

```
FOnlineAsyncEventSteamStatsReceived::~FOnlineAsyncEventSteamStatsReceived()
```

AST · строки 355–357

```
356 Пустое тело функции.
```

<a id="sym-555636"></a>

## FOnlineAsyncEventSteamStatsReceived::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 362 · function

```
FString FOnlineAsyncEventSteamStatsReceived::ToString() const
```

AST · строки 362–365

```
364 Возвращает FString::Printf(TEXT("FOnlineAsyncEventSteamStatsReceived bWasSuccessful: %d User: %s Result: %s"), (StatsReceivedResult == k_EResultOK) ? 1 : 0, *UserId->ToDebugString(), *SteamResultString(StatsReceivedResult))
```

<a id="sym-555637"></a>

## FOnlineAsyncTaskManagerSteam::OnUserStatsReceived

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 374 · function

```
void FOnlineAsyncTaskManagerSteam::OnUserStatsReceived(UserStatsReceived_t * CallbackData)
```

AST · строки 374–401

```
376 Объявляет — const CGameID GameID(SteamSubsystem->GetSteamAppId());
377 Если (GameID.ToUint64() == CallbackData->m_nGameID)
379   Объявляет — const FUniqueNetIdSteamRef UserId = FUniqueNetIdSteam::Create(CallbackData->m_steamIDUser);
380   Если (CallbackData->m_eResult != k_EResultOK)
382     Если (CallbackData->m_eResult == k_EResultFail)
384       Вызывает UE_LOG_ONLINE(Warning, TEXT("Failed to obtain steam user stats, user: %s has no stats entries"), *UserId->ToDebugString())
386     Иначе
388       Вызывает UE_LOG_ONLINE(Warning, TEXT("Failed to obtain steam user stats, user: %s error: %s"), *UserId->ToDebugString(), *SteamResultString(CallbackData->m_eResult))
393   Объявляет — FOnlineAsyncEventSteamStatsReceived* NewEvent = new FOnlineAsyncEventSteamStatsReceived(SteamSubsystem, *UserId, CallbackData->m_eResult);
394   Вызывает UE_LOG_ONLINE(Verbose, TEXT("%s"), *NewEvent->ToString())
395   Вызывает AddToOutQueue(NewEvent)
397 Иначе
399   Вызывает UE_LOG_ONLINE(Warning, TEXT("Obtained steam user stats, but for wrong game! Ignoring."))
```

<a id="sym-555638"></a>

## FOnlineAsyncEventSteamStatsStored::FOnlineAsyncEventSteamStatsStored

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 417 · prototype

```
FOnlineAsyncEventSteamStatsStored::FOnlineAsyncEventSteamStatsStored()
```

Явное объявление · строки 417–417

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-555639"></a>

## FOnlineAsyncEventSteamStatsStored::FOnlineAsyncEventSteamStatsStored

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 421 · function

```
FOnlineAsyncEventSteamStatsStored::FOnlineAsyncEventSteamStatsStored(FOnlineSubsystemSteam * InSubsystem,const FUniqueNetIdSteam & InUserId,EResult InResult)
```

AST · строки 421–426

```
421 Инициализирует — : FOnlineAsyncEvent(InSubsystem), UserId(InUserId.AsShared()), StatsStoredResult(InResult)
425 Пустое тело функции.
```

<a id="sym-555640"></a>

## FOnlineAsyncEventSteamStatsStored::~FOnlineAsyncEventSteamStatsStored

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 428 · function

```
FOnlineAsyncEventSteamStatsStored::~FOnlineAsyncEventSteamStatsStored()
```

AST · строки 428–430

```
429 Пустое тело функции.
```

<a id="sym-555641"></a>

## FOnlineAsyncEventSteamStatsStored::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 435 · function

```
FString FOnlineAsyncEventSteamStatsStored::ToString() const
```

AST · строки 435–438

```
437 Возвращает FString::Printf(TEXT("FOnlineAsyncEventSteamStatsStored bWasSuccessful: %d User: %s Result: %s"), (StatsStoredResult == k_EResultOK) ? 1 : 0, *UserId->ToDebugString(), *SteamResultString(StatsStoredResult))
```

<a id="sym-555642"></a>

## FOnlineAsyncEventSteamStatsStored::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 444 · function

```
void FOnlineAsyncEventSteamStatsStored::Finalize()
```

AST · строки 444–449

```
446 Вызывает FOnlineAsyncEvent::Finalize()
447 Объявляет — FOnlineLeaderboardsSteamPtr Leaderboards = StaticCastSharedPtr<FOnlineLeaderboardsSteam>(Subsystem->GetLeaderboardsInterface());
448 Вызывает Leaderboards->UserStatsStoreStatsFinishedDelegate.ExecuteIfBound(StatsStoredResult == k_EResultOK ? EOnlineAsyncTaskState::Done : EOnlineAsyncTaskState::Failed)
```

<a id="sym-555643"></a>

## FOnlineAsyncTaskManagerSteam::OnUserStatsStored

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 459 · function

```
void FOnlineAsyncTaskManagerSteam::OnUserStatsStored(UserStatsStored_t * CallbackData)
```

AST · строки 459–486

```
461 Объявляет — const CGameID GameID(SteamSubsystem->GetSteamAppId());
462 Если (GameID.ToUint64() == CallbackData->m_nGameID)
465   Объявляет — const FUniqueNetIdSteamRef UserId = FUniqueNetIdSteam::Create(SteamUser()->GetSteamID());
466   Если (CallbackData->m_eResult != k_EResultOK)
468     Если (CallbackData->m_eResult == k_EResultInvalidParam)
470       Вызывает UE_LOG_ONLINE(Warning, TEXT("Invalid stats data set, stats have been reverted to state prior to last write."))
472     Иначе
474       Вызывает UE_LOG_ONLINE(Warning, TEXT("Failed to store steam user stats, error: %s"), *SteamResultString(CallbackData->m_eResult))
478   Объявляет — FOnlineAsyncEventSteamStatsStored* NewEvent = new FOnlineAsyncEventSteamStatsStored(SteamSubsystem, *UserId, CallbackData->m_eResult);
479   Вызывает UE_LOG_ONLINE(Verbose, TEXT("%s"), *NewEvent->ToString())
480   Вызывает AddToOutQueue(NewEvent)
482 Иначе
484   Вызывает UE_LOG_ONLINE(Warning, TEXT("Stored steam user stats, but for wrong game! Ignoring."))
```

<a id="sym-555644"></a>

## FOnlineAsyncEventSteamStatsUnloaded::FOnlineAsyncEventSteamStatsUnloaded

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 500 · prototype

```
FOnlineAsyncEventSteamStatsUnloaded::FOnlineAsyncEventSteamStatsUnloaded()
```

Явное объявление · строки 500–500

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-555645"></a>

## FOnlineAsyncEventSteamStatsUnloaded::FOnlineAsyncEventSteamStatsUnloaded

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 504 · function

```
FOnlineAsyncEventSteamStatsUnloaded::FOnlineAsyncEventSteamStatsUnloaded(FOnlineSubsystemSteam * InSubsystem,const FUniqueNetIdSteam & InUserId)
```

AST · строки 504–508

```
504 Инициализирует — : FOnlineAsyncEvent(InSubsystem), UserId(InUserId.AsShared())
507 Пустое тело функции.
```

<a id="sym-555646"></a>

## FOnlineAsyncEventSteamStatsUnloaded::~FOnlineAsyncEventSteamStatsUnloaded

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 510 · function

```
FOnlineAsyncEventSteamStatsUnloaded::~FOnlineAsyncEventSteamStatsUnloaded()
```

AST · строки 510–512

```
511 Пустое тело функции.
```

<a id="sym-555647"></a>

## FOnlineAsyncEventSteamStatsUnloaded::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 517 · function

```
FString FOnlineAsyncEventSteamStatsUnloaded::ToString() const
```

AST · строки 517–520

```
519 Возвращает FString::Printf(TEXT("FOnlineAsyncEventSteamStatsUnloaded UserId: %s"), *UserId->ToDebugString())
```

<a id="sym-555648"></a>

## FOnlineAsyncTaskManagerSteam::OnUserStatsUnloaded

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 529 · function

```
void FOnlineAsyncTaskManagerSteam::OnUserStatsUnloaded(UserStatsUnloaded_t * CallbackData)
```

AST · строки 529–534

```
531 Объявляет — FOnlineAsyncEventSteamStatsUnloaded* NewEvent = new FOnlineAsyncEventSteamStatsUnloaded(SteamSubsystem, *FUniqueNetIdSteam::Create(CallbackData->m_steamIDUser));
532 Вызывает UE_LOG_ONLINE(Verbose, TEXT("%s"), *NewEvent->ToString())
533 Вызывает AddToOutQueue(NewEvent)
```

<a id="sym-555649"></a>

## FOnlineAsyncTaskManagerSteam::OnExternalUITriggered

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 541 · function

```
void FOnlineAsyncTaskManagerSteam::OnExternalUITriggered(GameOverlayActivated_t * CallbackData)
```

AST · строки 541–546

```
543 Объявляет — FOnlineAsyncEventSteamExternalUITriggered* NewEvent = new FOnlineAsyncEventSteamExternalUITriggered(SteamSubsystem, (CallbackData->m_bActive != 0) ? true : false);
544 Вызывает UE_LOG_ONLINE(Verbose, TEXT("%s"), *NewEvent->ToString())
545 Вызывает AddToOutQueue(NewEvent)
```

<a id="sym-555650"></a>

## FOnlineAsyncEventSteamServerConnectionState::FOnlineAsyncEventSteamServerConnectionState

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 557 · function

```
FOnlineAsyncEventSteamServerConnectionState::FOnlineAsyncEventSteamServerConnectionState()
```

AST · строки 557–560

```
557 Инициализирует — : ConnectionState(EOnlineServerConnectionStatus::NotConnected)
559 Пустое тело функции.
```

<a id="sym-555651"></a>

## FOnlineAsyncEventSteamServerConnectionState::FOnlineAsyncEventSteamServerConnectionState

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 564 · function

```
FOnlineAsyncEventSteamServerConnectionState::FOnlineAsyncEventSteamServerConnectionState(FOnlineSubsystemSteam * InSubsystem,EOnlineServerConnectionStatus::Type InConnectionState)
```

AST · строки 564–568

```
564 Инициализирует — : FOnlineAsyncEvent(InSubsystem), ConnectionState(InConnectionState)
567 Пустое тело функции.
```

<a id="sym-555652"></a>

## FOnlineAsyncEventSteamServerConnectionState::~FOnlineAsyncEventSteamServerConnectionState

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 570 · function

```
FOnlineAsyncEventSteamServerConnectionState::~FOnlineAsyncEventSteamServerConnectionState()
```

AST · строки 570–572

```
571 Пустое тело функции.
```

<a id="sym-555653"></a>

## FOnlineAsyncEventSteamServerConnectionState::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 577 · function

```
FString FOnlineAsyncEventSteamServerConnectionState::ToString() const
```

AST · строки 577–580

```
579 Возвращает FString::Printf(TEXT("FOnlineAsyncEventSteamServerConnectionState StateChange: %s"), EOnlineServerConnectionStatus::ToString(ConnectionState))
```

<a id="sym-555654"></a>

## FOnlineAsyncEventSteamServerConnectionState::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 586 · function

```
void FOnlineAsyncEventSteamServerConnectionState::Finalize()
```

AST · строки 586–589

```
588 Вызывает Subsystem->TriggerOnConnectionStatusChangedDelegates(Subsystem->GetSubsystemName().ToString(), EOnlineServerConnectionStatus::Normal, ConnectionState)
```

<a id="sym-555655"></a>

## FOnlineAsyncTaskManagerSteam::OnSteamServersConnected

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 595 · function

```
void FOnlineAsyncTaskManagerSteam::OnSteamServersConnected(SteamServersConnected_t * CallbackData)
```

AST · строки 595–600

```
597 Объявляет — FOnlineAsyncEventSteamServerConnectionState* NewEvent = new FOnlineAsyncEventSteamServerConnectionState(SteamSubsystem, EOnlineServerConnectionStatus::Connected);
598 Вызывает UE_LOG_ONLINE(Verbose, TEXT("%s"), *NewEvent->ToString())
599 Вызывает AddToOutQueue(NewEvent)
```

<a id="sym-555656"></a>

## FOnlineAsyncTaskManagerSteam::OnSteamServersDisconnected

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 605 · function

```
void FOnlineAsyncTaskManagerSteam::OnSteamServersDisconnected(SteamServersDisconnected_t * CallbackData)
```

AST · строки 605–610

```
607 Объявляет — FOnlineAsyncEventSteamServerConnectionState* NewEvent = new FOnlineAsyncEventSteamServerConnectionState(SteamSubsystem, SteamConnectionResult(CallbackData->m_eResult));
608 Вызывает UE_LOG_ONLINE(Verbose, TEXT("%s"), *NewEvent->ToString())
609 Вызывает AddToOutQueue(NewEvent)
```

<a id="sym-555657"></a>

## FOnlineAsyncEventSteamServerDisconnectedGS::FOnlineAsyncEventSteamServerDisconnectedGS

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 623 · function

```
FOnlineAsyncEventSteamServerDisconnectedGS::FOnlineAsyncEventSteamServerDisconnectedGS()
```

AST · строки 623–625

```
624 Пустое тело функции.
```

<a id="sym-555658"></a>

## FOnlineAsyncEventSteamServerDisconnectedGS::FOnlineAsyncEventSteamServerDisconnectedGS

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 629 · function

```
FOnlineAsyncEventSteamServerDisconnectedGS::FOnlineAsyncEventSteamServerDisconnectedGS(FOnlineSubsystemSteam * InSubsystem,SteamServersDisconnected_t & InResults)
```

AST · строки 629–633

```
629 Инициализирует — : FOnlineAsyncEvent(InSubsystem), CallbackResults(InResults)
632 Пустое тело функции.
```

<a id="sym-555659"></a>

## FOnlineAsyncEventSteamServerDisconnectedGS::~FOnlineAsyncEventSteamServerDisconnectedGS

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 635 · function

```
FOnlineAsyncEventSteamServerDisconnectedGS::~FOnlineAsyncEventSteamServerDisconnectedGS()
```

AST · строки 635–637

```
636 Пустое тело функции.
```

<a id="sym-555660"></a>

## FOnlineAsyncEventSteamServerDisconnectedGS::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 642 · function

```
FString FOnlineAsyncEventSteamServerDisconnectedGS::ToString() const
```

AST · строки 642–645

```
644 Возвращает FString::Printf(TEXT("FOnlineAsyncEventSteamServerDisconnectedGS Result: %s"), *SteamResultString(CallbackResults.m_eResult))
```

<a id="sym-555661"></a>

## FOnlineAsyncEventSteamServerDisconnectedGS::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 651 · function

```
void FOnlineAsyncEventSteamServerDisconnectedGS::Finalize()
```

AST · строки 651–673

```
653 Объявляет — bool bTriggerConnectionStatusUpdate = true;
654 Объявляет — FOnlineSessionSteamPtr SessionInt = StaticCastSharedPtr<FOnlineSessionSteam>(Subsystem->GetSessionInterface());
655 Если (SessionInt.IsValid())
657   Записывает в SessionInt->bSteamworksGameServerConnected значение false
658   Записывает в SessionInt->GameServerSteamId значение NULL
661   Объявляет — FNamedOnlineSession* Session = SessionInt->GetGameServerSession();
662   Если (Session && Session->SessionState == EOnlineSessionState::Destroying)
664     Записывает в bTriggerConnectionStatusUpdate значение false
668 Если (bTriggerConnectionStatusUpdate)
670   Объявляет — EOnlineServerConnectionStatus::Type ConnectionState = SteamConnectionResult(CallbackResults.m_eResult);
671   Вызывает Subsystem->TriggerOnConnectionStatusChangedDelegates(Subsystem->GetSubsystemName().ToString(), EOnlineServerConnectionStatus::Normal, ConnectionState)
```

<a id="sym-555662"></a>

## FOnlineAsyncTaskManagerSteam::OnSteamServersDisconnectedGS

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 679 · function

```
void FOnlineAsyncTaskManagerSteam::OnSteamServersDisconnectedGS(SteamServersDisconnected_t * CallbackData)
```

AST · строки 679–684

```
681 Объявляет — FOnlineAsyncEventSteamServerDisconnectedGS* NewEvent = new FOnlineAsyncEventSteamServerDisconnectedGS(SteamSubsystem, *CallbackData);
682 Вызывает UE_LOG_ONLINE(Verbose, TEXT("%s"), *NewEvent->ToString())
683 Вызывает AddToOutQueue(NewEvent)
```

<a id="sym-555663"></a>

## FOnlineAsyncEventSteamServerFailedGS::FOnlineAsyncEventSteamServerFailedGS

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 697 · function

```
FOnlineAsyncEventSteamServerFailedGS::FOnlineAsyncEventSteamServerFailedGS()
```

AST · строки 697–699

```
698 Пустое тело функции.
```

<a id="sym-555664"></a>

## FOnlineAsyncEventSteamServerFailedGS::FOnlineAsyncEventSteamServerFailedGS

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 703 · function

```
FOnlineAsyncEventSteamServerFailedGS::FOnlineAsyncEventSteamServerFailedGS(FOnlineSubsystemSteam * InSubsystem,SteamServerConnectFailure_t & InResults)
```

AST · строки 703–707

```
703 Инициализирует — : FOnlineAsyncEvent(InSubsystem), CallbackResults(InResults)
706 Пустое тело функции.
```

<a id="sym-555665"></a>

## FOnlineAsyncEventSteamServerFailedGS::~FOnlineAsyncEventSteamServerFailedGS

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 709 · function

```
FOnlineAsyncEventSteamServerFailedGS::~FOnlineAsyncEventSteamServerFailedGS()
```

AST · строки 709–711

```
710 Пустое тело функции.
```

<a id="sym-555666"></a>

## FOnlineAsyncEventSteamServerFailedGS::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 716 · function

```
FString FOnlineAsyncEventSteamServerFailedGS::ToString() const
```

AST · строки 716–719

```
718 Возвращает FString::Printf(TEXT("FOnlineAsyncEventSteamServerFailedGS Result: %s"), *SteamResultString(CallbackResults.m_eResult))
```

<a id="sym-555667"></a>

## FOnlineAsyncEventSteamServerFailedGS::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 725 · function

```
void FOnlineAsyncEventSteamServerFailedGS::Finalize()
```

AST · строки 725–731

```
727 Если (Subsystem)
729   Вызывает Subsystem->TriggerOnSteamServerLoginCompletedDelegates(false)
```

<a id="sym-555668"></a>

## FOnlineAsyncTaskManagerSteam::OnSteamServersConnectFailureGS

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 737 · function

```
void FOnlineAsyncTaskManagerSteam::OnSteamServersConnectFailureGS(SteamServerConnectFailure_t * CallbackData)
```

AST · строки 737–746

```
740 Если (!CallbackData->m_bStillRetrying)
742   Объявляет — FOnlineAsyncEventSteamServerFailedGS* NewEvent = new FOnlineAsyncEventSteamServerFailedGS(SteamSubsystem, *CallbackData);
743   Вызывает UE_LOG_ONLINE(Verbose, TEXT("%s"), *NewEvent->ToString())
744   Вызывает AddToOutQueue(NewEvent)
```

<a id="sym-555669"></a>

## FOnlineAsyncEventSteamServerPolicyResponseGS::FOnlineAsyncEventSteamServerPolicyResponseGS

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 759 · function

```
FOnlineAsyncEventSteamServerPolicyResponseGS::FOnlineAsyncEventSteamServerPolicyResponseGS()
```

AST · строки 759–761

```
760 Пустое тело функции.
```

<a id="sym-555670"></a>

## FOnlineAsyncEventSteamServerPolicyResponseGS::FOnlineAsyncEventSteamServerPolicyResponseGS

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 765 · function

```
FOnlineAsyncEventSteamServerPolicyResponseGS::FOnlineAsyncEventSteamServerPolicyResponseGS(FOnlineSubsystemSteam * InSubsystem,GSPolicyResponse_t & InResults)
```

AST · строки 765–769

```
765 Инициализирует — : FOnlineAsyncEvent(InSubsystem), CallbackResults(InResults)
768 Пустое тело функции.
```

<a id="sym-555671"></a>

## FOnlineAsyncEventSteamServerPolicyResponseGS::~FOnlineAsyncEventSteamServerPolicyResponseGS

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 771 · function

```
FOnlineAsyncEventSteamServerPolicyResponseGS::~FOnlineAsyncEventSteamServerPolicyResponseGS()
```

AST · строки 771–773

```
772 Пустое тело функции.
```

<a id="sym-555672"></a>

## FOnlineAsyncEventSteamServerPolicyResponseGS::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 778 · function

```
FString FOnlineAsyncEventSteamServerPolicyResponseGS::ToString() const
```

AST · строки 778–781

```
780 Возвращает FString::Printf(TEXT("FOnlineAsyncEventSteamServerPolicyResponseGS Secure: %d"), CallbackResults.m_bSecure)
```

<a id="sym-555673"></a>

## FOnlineAsyncEventSteamServerPolicyResponseGS::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 787 · function

```
void FOnlineAsyncEventSteamServerPolicyResponseGS::Finalize()
```

AST · строки 787–798

```
789 Объявляет — FOnlineSessionSteamPtr SessionInt = StaticCastSharedPtr<FOnlineSessionSteam>(Subsystem->GetSessionInterface());
790 Если (SessionInt.IsValid())
792   Записывает в SessionInt->bPolicyResponseReceived значение true
793   Если (!SessionInt->bSteamworksGameServerConnected || !SessionInt->GameServerSteamId->IsValid())
795     Вызывает UE_LOG_ONLINE(Warning, TEXT("Unexpected GSPolicyResponse callback"))
```

<a id="sym-555674"></a>

## FOnlineAsyncTaskManagerSteam::OnPolicyResponseGS

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 804 · function

```
void FOnlineAsyncTaskManagerSteam::OnPolicyResponseGS(GSPolicyResponse_t * CallbackData)
```

AST · строки 804–809

```
806 Объявляет — FOnlineAsyncEventSteamServerPolicyResponseGS* NewEvent = new FOnlineAsyncEventSteamServerPolicyResponseGS(SteamSubsystem, *CallbackData);
807 Вызывает UE_LOG_ONLINE(Verbose, TEXT("%s"), *NewEvent->ToString())
808 Вызывает AddToOutQueue(NewEvent)
```

<a id="sym-555675"></a>

## FOnlineAsyncEventSteamGetTicketForWebApiResponse::FOnlineAsyncEventSteamGetTicketForWebApiResponse

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 817 · function

```
FOnlineAsyncEventSteamGetTicketForWebApiResponse::FOnlineAsyncEventSteamGetTicketForWebApiResponse(FOnlineSubsystemSteam * InSubsystem,const GetTicketForWebApiResponse_t & InResults)
```

AST · строки 817–821

```
818 Инициализирует — : FOnlineAsyncEvent(InSubsystem) , CallbackResults(InResults)
820 Пустое тело функции.
```

<a id="sym-555676"></a>

## FOnlineAsyncEventSteamGetTicketForWebApiResponse::~FOnlineAsyncEventSteamGetTicketForWebApiResponse

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 823 · function

```
FOnlineAsyncEventSteamGetTicketForWebApiResponse::~FOnlineAsyncEventSteamGetTicketForWebApiResponse()
```

AST · строки 823–825

```
824 Пустое тело функции.
```

<a id="sym-555677"></a>

## FOnlineAsyncEventSteamGetTicketForWebApiResponse::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 830 · function

```
FString FOnlineAsyncEventSteamGetTicketForWebApiResponse::ToString() const
```

AST · строки 830–833

```
832 Возвращает FString::Printf(TEXT("FOnlineAsyncEventSteamGetTicketForWebApiResponse Received code %d."), (int32)CallbackResults.m_eResult)
```

<a id="sym-555678"></a>

## FOnlineAsyncEventSteamGetTicketForWebApiResponse::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 839 · function

```
void FOnlineAsyncEventSteamGetTicketForWebApiResponse::Finalize()
```

AST · строки 839–851

```
841 Объявляет — FOnlineAuthSteamPtr AuthInt = StaticCastSharedPtr<FOnlineAuthSteam>(Subsystem->GetAuthInterface());
842 Если (AuthInt.IsValid())
844   Объявляет — FString ResultToken = BytesToHex(CallbackResults.m_rgubTicket, CallbackResults.m_cubTicket);
845   Вызывает AuthInt->OnGetTicketForWebResponse(CallbackResults.m_hAuthTicket, ResultToken)
847 Иначе
849   Вызывает UE_LOG_ONLINE(Warning, TEXT("Auth interface is not valid!"))
```

<a id="sym-555679"></a>

## FOnlineAsyncTaskManagerSteam::OnGetTicketForWebApiResponse

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 854 · function

```
void FOnlineAsyncTaskManagerSteam::OnGetTicketForWebApiResponse(GetTicketForWebApiResponse_t * CallbackData)
```

AST · строки 854–859

```
856 Объявляет — FOnlineAsyncEventSteamGetTicketForWebApiResponse* NewEvent = new FOnlineAsyncEventSteamGetTicketForWebApiResponse(SteamSubsystem, *CallbackData);
857 Вызывает UE_LOG_ONLINE(Verbose, TEXT("%s"), *NewEvent->ToString())
858 Вызывает AddToOutQueue(NewEvent)
```

<a id="sym-555680"></a>

## FOnlineAsyncEventSteamAuthenticationResponse::FOnlineAsyncEventSteamAuthenticationResponse

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 867 · function

```
FOnlineAsyncEventSteamAuthenticationResponse::FOnlineAsyncEventSteamAuthenticationResponse()
```

AST · строки 867–869

```
868 Пустое тело функции.
```

<a id="sym-555681"></a>

## FOnlineAsyncEventSteamAuthenticationResponse::FOnlineAsyncEventSteamAuthenticationResponse

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 872 · function

```
FOnlineAsyncEventSteamAuthenticationResponse::FOnlineAsyncEventSteamAuthenticationResponse(FOnlineSubsystemSteam * InSubsystem,const ValidateAuthTicketResponse_t & InResults,bool bInServerCall)
```

AST · строки 872–877

```
872 Инициализирует — : FOnlineAsyncEvent(InSubsystem), CallbackResults(InResults), bIsServer(bInServerCall)
876 Пустое тело функции.
```

<a id="sym-555682"></a>

## FOnlineAsyncEventSteamAuthenticationResponse::~FOnlineAsyncEventSteamAuthenticationResponse

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 879 · function

```
FOnlineAsyncEventSteamAuthenticationResponse::~FOnlineAsyncEventSteamAuthenticationResponse()
```

AST · строки 879–881

```
880 Пустое тело функции.
```

<a id="sym-555683"></a>

## FOnlineAsyncEventSteamAuthenticationResponse::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 886 · function

```
FString FOnlineAsyncEventSteamAuthenticationResponse::ToString() const
```

AST · строки 886–889

```
888 Возвращает FString::Printf(TEXT("FOnlineAsyncEventSteamAuthenticationResponse Received code %d. Is server? %d"), (int32)CallbackResults.m_eAuthSessionResponse, bIsServer)
```

<a id="sym-555684"></a>

## FOnlineAsyncEventSteamAuthenticationResponse::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 895 · function

```
void FOnlineAsyncEventSteamAuthenticationResponse::Finalize()
```

AST · строки 895–906

```
897 Объявляет — FOnlineAuthSteamPtr AuthInt = StaticCastSharedPtr<FOnlineAuthSteam>(Subsystem->GetAuthInterface());
898 Если (AuthInt.IsValid())
900   Вызывает AuthInt->OnAuthResult(*FUniqueNetIdSteam::Create(CallbackResults.m_SteamID), CallbackResults.m_eAuthSessionResponse)
902 Иначе
904   Вызывает UE_LOG_ONLINE(Warning, TEXT("Auth interface is not valid!"))
```

<a id="sym-555685"></a>

## FOnlineAsyncTaskManagerSteam::OnAuthenticationResponseGS

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 912 · function

```
void FOnlineAsyncTaskManagerSteam::OnAuthenticationResponseGS(ValidateAuthTicketResponse_t * CallbackData)
```

AST · строки 912–917

```
914 Объявляет — FOnlineAsyncEventSteamAuthenticationResponse* NewEvent = new FOnlineAsyncEventSteamAuthenticationResponse(SteamSubsystem, *CallbackData, true);
915 Вызывает UE_LOG_ONLINE(Verbose, TEXT("%s"), *NewEvent->ToString())
916 Вызывает AddToOutQueue(NewEvent)
```

<a id="sym-555686"></a>

## FOnlineAsyncTaskManagerSteam::OnAuthenticationResponse

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 922 · function

```
void FOnlineAsyncTaskManagerSteam::OnAuthenticationResponse(ValidateAuthTicketResponse_t * CallbackData)
```

AST · строки 922–927

```
924 Объявляет — FOnlineAsyncEventSteamAuthenticationResponse* NewEvent = new FOnlineAsyncEventSteamAuthenticationResponse(SteamSubsystem, *CallbackData, false);
925 Вызывает UE_LOG_ONLINE(Verbose, TEXT("%s"), *NewEvent->ToString())
926 Вызывает AddToOutQueue(NewEvent)
```

<a id="sym-555687"></a>

## FOnlineAsyncEventSteamShutdown::FOnlineAsyncEventSteamShutdown

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 934 · function

```
FOnlineAsyncEventSteamShutdown::FOnlineAsyncEventSteamShutdown()
```

AST · строки 934–937

```
934 Инициализирует — : FOnlineAsyncEvent(NULL)
936 Пустое тело функции.
```

<a id="sym-555688"></a>

## FOnlineAsyncEventSteamShutdown::FOnlineAsyncEventSteamShutdown

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 941 · function

```
FOnlineAsyncEventSteamShutdown::FOnlineAsyncEventSteamShutdown(FOnlineSubsystemSteam * InSubsystem)
```

AST · строки 941–944

```
941 Инициализирует — : FOnlineAsyncEvent(InSubsystem)
943 Пустое тело функции.
```

<a id="sym-555689"></a>

## FOnlineAsyncEventSteamShutdown::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 949 · function

```
FString FOnlineAsyncEventSteamShutdown::ToString() const
```

AST · строки 949–952

```
951 Возвращает FString::Printf(TEXT("FOnlineAsyncEventSteamShutdown shutdown received."))
```

<a id="sym-555690"></a>

## FOnlineAsyncEventSteamShutdown::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 958 · function

```
void FOnlineAsyncEventSteamShutdown::Finalize()
```

Передаёт управление FPlatformMisc::RequestExit с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 958–961

```
960 Вызывает FPlatformMisc::RequestExit(false)
```

<a id="sym-555691"></a>

## FOnlineAsyncTaskManagerSteam::OnSteamShutdown

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 969 · function

```
void FOnlineAsyncTaskManagerSteam::OnSteamShutdown(SteamShutdown_t * CallbackData)
```

AST · строки 969–974

```
971 Объявляет — FOnlineAsyncEventSteamShutdown* NewEvent = new FOnlineAsyncEventSteamShutdown(SteamSubsystem);
972 Вызывает UE_LOG_ONLINE(Verbose, TEXT("%s"), *NewEvent->ToString())
973 Вызывает AddToOutQueue(NewEvent)
```

<a id="sym-555692"></a>

## FOnlineAsyncEventSteamRichPresenceUpdate::FOnlineAsyncEventSteamRichPresenceUpdate

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 981 · prototype

```
FOnlineAsyncEventSteamRichPresenceUpdate::FOnlineAsyncEventSteamRichPresenceUpdate()
```

Явное объявление · строки 981–981

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-555693"></a>

## FOnlineAsyncEventSteamRichPresenceUpdate::FOnlineAsyncEventSteamRichPresenceUpdate

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 987 · function

```
FOnlineAsyncEventSteamRichPresenceUpdate::FOnlineAsyncEventSteamRichPresenceUpdate(FOnlineSubsystemSteam * InSubsystem,CSteamID InSteamId)
```

AST · строки 987–991

```
987 Инициализирует — : FOnlineAsyncEvent(InSubsystem), TargetSteamId(FUniqueNetIdSteam::Create(InSteamId))
990 Пустое тело функции.
```

<a id="sym-555694"></a>

## FOnlineAsyncEventSteamRichPresenceUpdate::FOnlineAsyncEventSteamRichPresenceUpdate

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 993 · function

```
FOnlineAsyncEventSteamRichPresenceUpdate::FOnlineAsyncEventSteamRichPresenceUpdate(FOnlineSubsystemSteam * InSubsystem,uint64 InSteamId)
```

AST · строки 993–997

```
993 Инициализирует — : FOnlineAsyncEvent(InSubsystem), TargetSteamId(FUniqueNetIdSteam::Create(InSteamId))
996 Пустое тело функции.
```

<a id="sym-555695"></a>

## FOnlineAsyncEventSteamRichPresenceUpdate::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 1002 · function

```
FString FOnlineAsyncEventSteamRichPresenceUpdate::ToString() const
```

AST · строки 1002–1005

```
1004 Возвращает FString::Printf(TEXT("FOnlineAsyncEventSteamRichPresenceUpdate got new information about user %s"), *TargetSteamId->ToString())
```

<a id="sym-555696"></a>

## FOnlineAsyncEventSteamRichPresenceUpdate::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 1011 · function

```
void FOnlineAsyncEventSteamRichPresenceUpdate::Finalize()
```

AST · строки 1011–1018

```
1013 Объявляет — FOnlinePresenceSteamPtr PresenceInterface = StaticCastSharedPtr<FOnlinePresenceSteam>(Subsystem->GetPresenceInterface());
1014 Если (PresenceInterface.IsValid())
1016   Вызывает PresenceInterface->UpdatePresenceForUser(*TargetSteamId)
```

<a id="sym-555697"></a>

## FOnlineAsyncTaskManagerSteam::OnRichPresenceUpdate

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 1026 · function

```
void FOnlineAsyncTaskManagerSteam::OnRichPresenceUpdate(FriendRichPresenceUpdate_t * CallbackData)
```

AST · строки 1026–1031

```
1028 Объявляет — FOnlineAsyncEventSteamRichPresenceUpdate* NewEvent = new FOnlineAsyncEventSteamRichPresenceUpdate(SteamSubsystem, CallbackData->m_steamIDFriend);
1029 Вызывает UE_LOG_ONLINE(Verbose, TEXT("%s"), *NewEvent->ToString())
1030 Вызывает AddToOutQueue(NewEvent)
```

<a id="sym-555698"></a>

## FOnlineAsyncTaskManagerSteam::OnFriendStatusUpdate

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.cpp, строка 1038 · function

```
void FOnlineAsyncTaskManagerSteam::OnFriendStatusUpdate(PersonaStateChange_t * CallbackData)
```

AST · строки 1038–1050

```
1040 Объявляет — int ChangedData = CallbackData->m_nChangeFlags;
1042 Объявляет — int RichPresenceWatchedEvents = (k_EPersonaChangeGameServer | k_EPersonaChangeGamePlayed | k_EPersonaChangeStatus | k_EPersonaChangeGoneOffline | k_EPersonaChangeComeOnline);
1044 Если (ChangedData & RichPresenceWatchedEvents)
1046   Объявляет — FOnlineAsyncEventSteamRichPresenceUpdate* NewEvent = new FOnlineAsyncEventSteamRichPresenceUpdate(SteamSubsystem, CallbackData->m_ulSteamID);
1047   Вызывает UE_LOG_ONLINE(Verbose, TEXT("%s"), *NewEvent->ToString())
1048   Вызывает AddToOutQueue(NewEvent)
```

<a id="sym-555699"></a>

## FOnlineAsyncTaskSteam::FOnlineAsyncTaskSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.h, строка 20 · function

```
FOnlineAsyncTaskSteam::FOnlineAsyncTaskSteam()
```

AST · строки 20–24

```
20 Инициализирует — : FOnlineAsyncTaskBasic(NULL), CallbackHandle(k_uAPICallInvalid)
23 Пустое тело функции.
```

<a id="sym-555700"></a>

## FOnlineAsyncTaskSteam::FOnlineAsyncTaskSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.h, строка 28 · function

```
FOnlineAsyncTaskSteam::FOnlineAsyncTaskSteam(class FOnlineSubsystemSteam * InSteamSubsystem,SteamAPICall_t InCallbackHandle)
```

AST · строки 28–32

```
28 Инициализирует — : FOnlineAsyncTaskBasic(InSteamSubsystem), CallbackHandle(InCallbackHandle)
31 Пустое тело функции.
```

<a id="sym-555701"></a>

## FOnlineAsyncTaskSteam::~FOnlineAsyncTaskSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.h, строка 34 · function

```
FOnlineAsyncTaskSteam::~FOnlineAsyncTaskSteam()
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-555702"></a>

## FOnlineAsyncTaskManagerSteam::STEAM_CALLBACK

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.h, строка 47 · prototype

```
FOnlineAsyncTaskManagerSteam::STEAM_CALLBACK(FOnlineAsyncTaskManagerSteam,OnSteamServersConnected,SteamServersConnected_t,OnSteamServersConnectedCallback)
```

[Одноимённые определения макроса](macros.md#macro-1839)

Комментарий исходника

```
Delegate registered with Steam to trigger when a user (client API) is connected to the Steam servers  (usually don't get this because we're already connected externally)
```

<a id="sym-555703"></a>

## FOnlineAsyncTaskManagerSteam::STEAM_CALLBACK

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.h, строка 49 · prototype

```
FOnlineAsyncTaskManagerSteam::STEAM_CALLBACK(FOnlineAsyncTaskManagerSteam,OnSteamServersDisconnected,SteamServersDisconnected_t,OnSteamServersDisconnectedCallback)
```

[Одноимённые определения макроса](macros.md#macro-1839)

Комментарий исходника

```
Delegate registered with Steam to trigger when a user (client API) is disconnected from the Steam servers.  All realtime services are disabled until a connect event above
```

<a id="sym-555704"></a>

## FOnlineAsyncTaskManagerSteam::STEAM_GAMESERVER_CALLBACK

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.h, строка 51 · prototype

```
FOnlineAsyncTaskManagerSteam::STEAM_GAMESERVER_CALLBACK(FOnlineAsyncTaskManagerSteam,OnSteamServersDisconnectedGS,SteamServersDisconnected_t,OnSteamServersDisconnectedGSCallback)
```

[Одноимённые определения макроса](macros.md#macro-1845)

Комментарий исходника

```
Delegate registered with Steam to trigger when a server (gameserver API) is disconnected from Steam.  Will occur on DestroySession()
```

<a id="sym-555705"></a>

## FOnlineAsyncTaskManagerSteam::STEAM_GAMESERVER_CALLBACK

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.h, строка 53 · prototype

```
FOnlineAsyncTaskManagerSteam::STEAM_GAMESERVER_CALLBACK(FOnlineAsyncTaskManagerSteam,OnSteamServersConnectFailureGS,SteamServerConnectFailure_t,OnSteamServersConnectFailureGSCallback)
```

[Одноимённые определения макроса](macros.md#macro-1845)

Комментарий исходника

```
Delegate registered with Steam to trigger when a server (gameserver API) connection fails.
```

<a id="sym-555706"></a>

## FOnlineAsyncTaskManagerSteam::STEAM_GAMESERVER_CALLBACK

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.h, строка 55 · prototype

```
FOnlineAsyncTaskManagerSteam::STEAM_GAMESERVER_CALLBACK(FOnlineAsyncTaskManagerSteam,OnPolicyResponseGS,GSPolicyResponse_t,OnPolicyResponseGSCallback)
```

[Одноимённые определения макроса](macros.md#macro-1845)

Комментарий исходника

```
Delegate registered with Steam to trigger when a server (gameserver API) is properly connected to Steam servers, logon isn't complete until this occurs
```

<a id="sym-555707"></a>

## FOnlineAsyncTaskManagerSteam::STEAM_CALLBACK

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.h, строка 58 · prototype

```
FOnlineAsyncTaskManagerSteam::STEAM_CALLBACK(FOnlineAsyncTaskManagerSteam,OnGetTicketForWebApiResponse,GetTicketForWebApiResponse_t,OnGetTicketForWebApiResponseCallback)
```

[Одноимённые определения макроса](macros.md#macro-1839)

Комментарий исходника

```
Delegate registered with Steam to trigger when a user (client API) gets a response for a GetTicketForWebApiResponse request
```

<a id="sym-555708"></a>

## FOnlineAsyncTaskManagerSteam::STEAM_GAMESERVER_CALLBACK

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.h, строка 60 · prototype

```
FOnlineAsyncTaskManagerSteam::STEAM_GAMESERVER_CALLBACK(FOnlineAsyncTaskManagerSteam,OnAuthenticationResponseGS,ValidateAuthTicketResponse_t,OnAuthenticationResponseGSCallback)
```

[Одноимённые определения макроса](macros.md#macro-1845)

Комментарий исходника

```
Delegate registered with Steam to trigger when a server (gameserver API) gets a response for a Steam session authentication ticket request
```

<a id="sym-555709"></a>

## FOnlineAsyncTaskManagerSteam::STEAM_CALLBACK

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.h, строка 62 · prototype

```
FOnlineAsyncTaskManagerSteam::STEAM_CALLBACK(FOnlineAsyncTaskManagerSteam,OnAuthenticationResponse,ValidateAuthTicketResponse_t,OnAuthenticationResponseCallback)
```

[Одноимённые определения макроса](macros.md#macro-1839)

Комментарий исходника

```
Delegate registered with Steam to trigger when a user (client API) gets a response for a Steam session authentication ticket request
```

<a id="sym-555710"></a>

## FOnlineAsyncTaskManagerSteam::STEAM_CALLBACK

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.h, строка 65 · prototype

```
FOnlineAsyncTaskManagerSteam::STEAM_CALLBACK(FOnlineAsyncTaskManagerSteam,OnInviteAccepted,GameRichPresenceJoinRequested_t,OnInviteAcceptedCallback)
```

[Одноимённые определения макроса](macros.md#macro-1839)

Комментарий исходника

```
Delegate registered with Steam to trigger when a user accepts an invite request to a non lobby session
```

<a id="sym-555711"></a>

## FOnlineAsyncTaskManagerSteam::STEAM_CALLBACK

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.h, строка 67 · prototype

```
FOnlineAsyncTaskManagerSteam::STEAM_CALLBACK(FOnlineAsyncTaskManagerSteam,OnLobbyInviteAccepted,GameLobbyJoinRequested_t,OnLobbyInviteAcceptedCallback)
```

[Одноимённые определения макроса](macros.md#macro-1839)

Комментарий исходника

```
Delegate registered with Steam to trigger when a user attempts JIP (via Steam client) or accepts an invite request (via Steam client) to a lobby session
```

<a id="sym-555712"></a>

## FOnlineAsyncTaskManagerSteam::STEAM_CALLBACK

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.h, строка 69 · prototype

```
FOnlineAsyncTaskManagerSteam::STEAM_CALLBACK(FOnlineAsyncTaskManagerSteam,OnLobbyEnter,LobbyEnter_t,OnLobbyEnterCallback)
```

[Одноимённые определения макроса](macros.md#macro-1839)

Комментарий исходника

```
Delegate registered with Steam to trigger when a user joins a lobby (successfully or not)
```

<a id="sym-555713"></a>

## FOnlineAsyncTaskManagerSteam::STEAM_CALLBACK

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.h, строка 71 · prototype

```
FOnlineAsyncTaskManagerSteam::STEAM_CALLBACK(FOnlineAsyncTaskManagerSteam,OnLobbyChatUpdate,LobbyChatUpdate_t,OnLobbyChatUpdateCallback)
```

[Одноимённые определения макроса](macros.md#macro-1839)

Комментарий исходника

```
Delegate registered with Steam to trigger when a lobby chat update occurs (usually users joining/leaving lobby)
```

<a id="sym-555714"></a>

## FOnlineAsyncTaskManagerSteam::STEAM_CALLBACK

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.h, строка 77 · prototype

```
FOnlineAsyncTaskManagerSteam::STEAM_CALLBACK(FOnlineAsyncTaskManagerSteam,OnLobbyDataUpdate,LobbyDataUpdate_t,OnLobbyDataUpdateCallback)
```

[Одноимённые определения макроса](macros.md#macro-1839)

Комментарий исходника

```
Delegate registered with Steam to trigger when a lobby update occurs
As host (or any client joined to the lobby), any call to SetLobbyData will trigger this
As client searching for lobbies, once per call to RequestLobbyData
```

<a id="sym-555715"></a>

## FOnlineAsyncTaskManagerSteam::STEAM_CALLBACK

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.h, строка 79 · prototype

```
FOnlineAsyncTaskManagerSteam::STEAM_CALLBACK(FOnlineAsyncTaskManagerSteam,OnUserStatsReceived,UserStatsReceived_t,OnUserStatsReceivedCallback)
```

[Одноимённые определения макроса](macros.md#macro-1839)

Комментарий исходника

```
Delegate registered with Steam to trigger when the currently logged in user receives their stats from RequestStats()
```

<a id="sym-555716"></a>

## FOnlineAsyncTaskManagerSteam::STEAM_CALLBACK

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.h, строка 81 · prototype

```
FOnlineAsyncTaskManagerSteam::STEAM_CALLBACK(FOnlineAsyncTaskManagerSteam,OnUserStatsStored,UserStatsStored_t,OnUserStatsStoredCallback)
```

[Одноимённые определения макроса](macros.md#macro-1839)

Комментарий исходника

```
Delegate registered with Steam to trigger when the currently logged in user has their stats stored
```

<a id="sym-555717"></a>

## FOnlineAsyncTaskManagerSteam::STEAM_CALLBACK

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.h, строка 83 · prototype

```
FOnlineAsyncTaskManagerSteam::STEAM_CALLBACK(FOnlineAsyncTaskManagerSteam,OnUserStatsUnloaded,UserStatsUnloaded_t,OnUserStatsUnloadedCallback)
```

[Одноимённые определения макроса](macros.md#macro-1839)

Комментарий исходника

```
Delegate registered with Steam to trigger when any previously requested user's stat are unloaded by the system
```

<a id="sym-555718"></a>

## FOnlineAsyncTaskManagerSteam::STEAM_CALLBACK

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.h, строка 85 · prototype

```
FOnlineAsyncTaskManagerSteam::STEAM_CALLBACK(FOnlineAsyncTaskManagerSteam,OnExternalUITriggered,GameOverlayActivated_t,OnExternalUITriggeredCallback)
```

[Одноимённые определения макроса](macros.md#macro-1839)

Комментарий исходника

```
Delegate registered with Steam to trigger when the Steam Overlay is activated
```

<a id="sym-555719"></a>

## FOnlineAsyncTaskManagerSteam::STEAM_CALLBACK

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.h, строка 87 · prototype

```
FOnlineAsyncTaskManagerSteam::STEAM_CALLBACK(FOnlineAsyncTaskManagerSteam,OnSteamShutdown,SteamShutdown_t,OnSteamShutdownCallback)
```

[Одноимённые определения макроса](macros.md#macro-1839)

Комментарий исходника

```
Delegate registered with Steam to trigger when Steam is shutting down
```

<a id="sym-555720"></a>

## FOnlineAsyncTaskManagerSteam::STEAM_CALLBACK

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.h, строка 89 · prototype

```
FOnlineAsyncTaskManagerSteam::STEAM_CALLBACK(FOnlineAsyncTaskManagerSteam,OnRichPresenceUpdate,FriendRichPresenceUpdate_t,OnRichPresenceUpdateCallback)
```

[Одноимённые определения макроса](macros.md#macro-1839)

Комментарий исходника

```
Delegate registered with Steam to trigger when Steam gets updates about user rich presence
```

<a id="sym-555721"></a>

## FOnlineAsyncTaskManagerSteam::STEAM_CALLBACK

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.h, строка 91 · prototype

```
FOnlineAsyncTaskManagerSteam::STEAM_CALLBACK(FOnlineAsyncTaskManagerSteam,OnFriendStatusUpdate,PersonaStateChange_t,OnFriendStatusUpdateCallback)
```

[Одноимённые определения макроса](macros.md#macro-1839)

Комментарий исходника

```
Delegate registered with Steam to trigger when Steam gets updates about friends status
```

<a id="sym-555722"></a>

## FOnlineAsyncTaskManagerSteam::FOnlineAsyncTaskManagerSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.h, строка 102 · function

```
FOnlineAsyncTaskManagerSteam::FOnlineAsyncTaskManagerSteam(class FOnlineSubsystemSteam * InOnlineSubsystem)
```

AST · строки 102–125

```
102 Инициализирует — : OnSteamServersConnectedCallback(this, &FOnlineAsyncTaskManagerSteam::OnSteamServersConnected), OnSteamServersDisconnectedCallback(this, &FOnlineAsyncTaskManagerSteam::OnSteamServersDisconnected), OnSteamServersDisconnectedGSCallback(this, &FOnlineAsyncTaskManagerSteam::OnSteamServersDisconnectedGS), OnSteamServersConnectFailureGSCallback(this, &FOnlineAsyncTaskManagerSteam::OnSteamServersConnectFailureGS), OnPolicyResponseGSCallback(this, &FOnlineAsyncTaskManagerSteam::OnPolicyResponseGS), OnGetTicketForWebApiResponseCallback(this, &FOnlineAsyncTaskManagerSteam::OnGetTicketForWebApiResponse), OnAuthenticationResponseGSCallback(this, &FOnlineAsyncTaskManagerSteam::OnAuthenticationResponseGS), OnAuthenticationResponseCallback(this, &FOnlineAsyncTaskManagerSteam::OnAuthenticationResponse), OnInviteAcceptedCallback(this, &FOnlineAsyncTaskManagerSteam::OnInviteAccepted), OnLobbyInviteAcceptedCallback(this, &FOnlineAsyncTaskManagerSteam::OnLobbyInviteAccepted), OnLobbyEnterCallback(this, &FOnlineAsyncTaskManagerSteam::OnLobbyEnter), OnLobbyChatUpdateCallback(this, &FOnlineAsyncTaskManagerSteam::OnLobbyChatUpdate), OnLobbyDataUpdateCallback(this, &FOnlineAsyncTaskManagerSteam::OnLobbyDataUpdate), OnUserStatsReceivedCallback(this, &FOnlineAsyncTaskManagerSteam::OnUserStatsReceived), OnUserStatsStoredCallback(this, &FOnlineAsyncTaskManagerSteam::OnUserStatsStored), OnUserStatsUnloadedCallback(this, &FOnlineAsyncTaskManagerSteam::OnUserStatsUnloaded), OnExternalUITriggeredCallback(this, &FOnlineAsyncTaskManagerSteam::OnExternalUITriggered), OnSteamShutdownCallback(this, &FOnlineAsyncTaskManagerSteam::OnSteamShutdown), OnRichPresenceUpdateCallback(this, &FOnlineAsyncTaskManagerSteam::OnRichPresenceUpdate), OnFriendStatusUpdateCallback(this, &FOnlineAsyncTaskManagerSteam::OnFriendStatusUpdate), SteamSubsystem(InOnlineSubsystem)
124 Пустое тело функции.
```

<a id="sym-555723"></a>

## FOnlineAsyncTaskManagerSteam::~FOnlineAsyncTaskManagerSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.h, строка 127 · function

```
FOnlineAsyncTaskManagerSteam::~FOnlineAsyncTaskManagerSteam()
```

AST · строки 127–129

```
128 Пустое тело функции.
```

<a id="sym-555724"></a>

## FOnlineAsyncTaskManagerSteam::OnlineTick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAsyncTaskManagerSteam.h, строка 132 · prototype

```
void FOnlineAsyncTaskManagerSteam::OnlineTick()
```

[Разбор связанной реализации](symbols-0556.md#sym-555612)

Комментарий исходника

```
FOnlineAsyncTaskManager
```

<a id="sym-555725"></a>

## FSteamAuthInfoData::FSteamAuthInfoData

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.cpp, строка 22 · function

```
FSteamAuthInfoData::FSteamAuthInfoData()
```

AST · строки 22–22

```
22 Инициализирует — : Type(ESteamAuthMsgType::None)
22 Пустое тело функции.
```

<a id="sym-555726"></a>

## FSteamAuthInfoData::FSteamAuthInfoData

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.cpp, строка 23 · function

```
FSteamAuthInfoData::FSteamAuthInfoData(ESteamAuthMsgType InType)
```

AST · строки 23–23

```
23 Инициализирует — : Type(InType)
23 Пустое тело функции.
```

<a id="sym-555727"></a>

## FSteamAuthInfoData::~FSteamAuthInfoData

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.cpp, строка 24 · function

```
FSteamAuthInfoData::~FSteamAuthInfoData()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-555728"></a>

## FSteamAuthInfoData::SerializeData

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.cpp, строка 28 · function

```
void FSteamAuthInfoData::SerializeData(FArchive & Ar)
```

AST · строки 28–31

```
30 Операция — Ar << Type
```

<a id="sym-555729"></a>

## operator <<

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.cpp, строка 33 · function

```
FArchive & operator <<(FArchive & Ar,FSteamAuthInfoData & AuthData)
```

Границы Ctags · строки 33–37

```
35 Вызывает AuthData.SerializeData(Ar)
36 Возвращает Ar
```

<a id="sym-555730"></a>

## FSteamAuthResult::FSteamAuthResult

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.cpp, строка 42 · function

```
FSteamAuthResult::FSteamAuthResult()
```

AST · строки 42–42

```
42 Инициализирует — : FSteamAuthInfoData(ESteamAuthMsgType::Result), bWasSuccess(false)
42 Пустое тело функции.
```

<a id="sym-555731"></a>

## FSteamAuthResult::~FSteamAuthResult

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.cpp, строка 43 · function

```
FSteamAuthResult::~FSteamAuthResult()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-555732"></a>

## FSteamAuthResult::SerializeData

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.cpp, строка 46 · function

```
void FSteamAuthResult::SerializeData(FArchive & Ar)
```

AST · строки 46–50

```
48 Вызывает FSteamAuthInfoData::SerializeData(Ar)
49 Операция — Ar << bWasSuccess
```

<a id="sym-555733"></a>

## operator <<

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.cpp, строка 52 · function

```
FArchive & operator <<(FArchive & Ar,FSteamAuthResult & AuthData)
```

Границы Ctags · строки 52–56

```
54 Вызывает AuthData.SerializeData(Ar)
55 Возвращает Ar
```

<a id="sym-555734"></a>

## FSteamAuthUserData::FSteamAuthUserData

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.cpp, строка 61 · function

```
FSteamAuthUserData::FSteamAuthUserData()
```

AST · строки 61–64

```
62 Инициализирует — : FSteamAuthInfoData(ESteamAuthMsgType::Auth) , SteamId(FUniqueNetIdSteam::EmptyId())
64 Пустое тело функции.
```

<a id="sym-555735"></a>

## FSteamAuthUserData::~FSteamAuthUserData

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.cpp, строка 66 · function

```
FSteamAuthUserData::~FSteamAuthUserData()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-555736"></a>

## FSteamAuthUserData::SerializeData

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.cpp, строка 70 · function

```
void FSteamAuthUserData::SerializeData(FArchive & Ar)
```

AST · строки 70–79

```
72 Вызывает FSteamAuthInfoData::SerializeData(Ar)
73 Если (Ar.IsLoading())
76   Записывает в SteamId значение FUniqueNetIdSteam::Create()
78 Операция — Ar << AuthKey << ConstCastSharedRef<FUniqueNetIdSteam>(SteamId)->UniqueNetId
```

<a id="sym-555737"></a>

## operator <<

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.cpp, строка 81 · function

```
FArchive & operator <<(FArchive & Ar,FSteamAuthUserData & AuthData)
```

Границы Ctags · строки 81–85

```
83 Вызывает AuthData.SerializeData(Ar)
84 Возвращает Ar
```

<a id="sym-555738"></a>

## FSteamAuthHandlerComponent::FSteamAuthHandlerComponent

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.cpp, строка 95 · function

```
FSteamAuthHandlerComponent::FSteamAuthHandlerComponent()
```

AST · строки 95–120

```
95 Инициализирует — : AuthInterface(nullptr), SteamUserPtr(SteamUser()), State(ESteamAuthHandlerState::Uninitialized), bIsEnabled(true), LastTimestamp(0.0f), TicketHandle(k_HAuthTicketInvalid), SteamId(SteamUserPtr ? FUniqueNetIdSteam::Create(SteamUserPtr->GetSteamID()) : FUniqueNetIdSteam::EmptyId())
104 Вызывает SetActive(true)
105 Записывает в bRequiresHandshake значение true
107 Объявляет — FOnlineSubsystemSteam* OSS = (FOnlineSubsystemSteam*)(IOnlineSubsystem::Get(STEAM_SUBSYSTEM));
108 Если (OSS != nullptr)
110   Записывает в AuthInterface значение OSS->GetAuthInterface()
111   Если (!AuthInterface.IsValid() || !AuthInterface->IsSessionAuthEnabled())
113     Записывает в bIsEnabled значение false
116 Иначе
118   Записывает в bIsEnabled значение false
```

<a id="sym-555739"></a>

## FSteamAuthHandlerComponent::~FSteamAuthHandlerComponent

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.cpp, строка 122 · function

```
FSteamAuthHandlerComponent::~FSteamAuthHandlerComponent()
```

AST · строки 122–137

```
124 Если (!bIsEnabled || !AuthInterface.IsValid())
126   Завершает вызов без значения
129 Если (Handler->Mode == UE::Handler::Mode::Client)
131   Вызывает AuthInterface->RevokeTicket(TicketHandle)
133 Иначе
135   Вызывает AuthInterface->RemoveUser(*SteamId)
```

<a id="sym-555740"></a>

## FSteamAuthHandlerComponent::CountBytes

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.cpp, строка 139 · function

```
void FSteamAuthHandlerComponent::CountBytes(FArchive & Ar) const
```

AST · строки 139–147

```
141 Вызывает HandlerComponent::CountBytes(Ar)
143 Объявляет — const SIZE_T SizeOfThis = sizeof(*this) - sizeof(HandlerComponent);
144 Вызывает Ar.CountBytes(SizeOfThis, SizeOfThis)
146 Вызывает UserTicket.CountBytes(Ar)
```

<a id="sym-555741"></a>

## FSteamAuthHandlerComponent::Initialize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.cpp, строка 149 · function

```
void FSteamAuthHandlerComponent::Initialize()
```

AST · строки 149–164

```
151 Если (!AuthInterface.IsValid() || !AuthInterface->IsSessionAuthEnabled())
153   Вызывает UE_LOG_ONLINE(Warning, TEXT("AUTH HANDLER: Deactivating due to missing requirements"))
154   Записывает в bIsEnabled значение false
155   Если (Handler != nullptr)
157     Вызывает SetComponentReady()
159   Иначе
161     Вызывает SetActive(false)
```

<a id="sym-555742"></a>

## FSteamAuthHandlerComponent::NotifyHandshakeBegin

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.cpp, строка 166 · function

```
void FSteamAuthHandlerComponent::NotifyHandshakeBegin()
```

AST · строки 166–182

```
168 Если (!bIsEnabled)
170   Завершает вызов без значения
173 Если (Handler->Mode == UE::Handler::Mode::Client)
175   Вызывает SendAuthKey(true)
177 Иначе
179   Вызывает SetState(ESteamAuthHandlerState::WaitingForKey)
180   Записывает в LastTimestamp значение FPlatformTime::Seconds()
```

<a id="sym-555743"></a>

## FSteamAuthHandlerComponent::SendAuthKey

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.cpp, строка 184 · function

```
void FSteamAuthHandlerComponent::SendAuthKey(bool bGenerateNewKey)
```

AST · строки 184–230

```
186 Объявляет — FBitWriter AuthDataPacket((sizeof(FSteamAuthUserData) + FOnlineAuthSteam::GetMaxTicketSizeInBytes()) * 8 + 1);
187 Объявляет — FSteamAuthUserData UserData;
188 Записывает в UserData.SteamId значение SteamId
190 Если (bGenerateNewKey || TicketHandle == k_HAuthTicketInvalid)
192   Записывает в UserTicket значение AuthInterface->GetAuthTicket(TicketHandle)
195 Ветка препроцессора — #if !UE_BUILD_SHIPPING
196   Если (ReusableKey.IsEmpty())
198     Записывает в ReusableKey значение UserTicket
200   Иначе
200     Если (AuthInterface->bReuseKey)
202       Записывает в UserTicket значение ReusableKey
205   Если (AuthInterface->bNeverSendKey)
207     Вызывает SetState(ESteamAuthHandlerState::SentAuthKey)
208     Завершает вызов без значения
211   Если (AuthInterface->bBadKey)
213     Записывает в UserTicket значение TEXT("THIS IS A BAD STEAM KEY")
216   Если (AuthInterface->bSendBadId)
218     Записывает в UserData.SteamId значение FUniqueNetIdSteam::EmptyId()
222 Записывает в UserData.AuthKey значение UserTicket
224 Вызывает AuthDataPacket.WriteBit(1)
225 Операция — AuthDataPacket << UserData
226 Вызывает SendPacket(AuthDataPacket)
228 Вызывает SetState(ESteamAuthHandlerState::SentAuthKey)
229 Вызывает UE_LOG_ONLINE(Log, TEXT("AUTH HANDLER: Sending auth key"))
```

<a id="sym-555744"></a>

## FSteamAuthHandlerComponent::SendAuthResult

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.cpp, строка 232 · function

```
bool FSteamAuthHandlerComponent::SendAuthResult()
```

AST · строки 232–249

```
235 Объявляет — bool AuthStatusResult = AuthInterface->AuthenticateUser(*SteamId);
237 Объявляет — FSteamAuthResult AllowedPacket;
238 Объявляет — FBitWriter ResultPacketWriter(sizeof(FSteamAuthResult) * 8 + 1, true);
239 Вызывает ResultPacketWriter.WriteBit(1)
241 Записывает в AllowedPacket.bWasSuccess значение AuthStatusResult
242 Операция — ResultPacketWriter << AllowedPacket
244 Вызывает SendPacket(ResultPacketWriter)
246 Вызывает UE_LOG_ONLINE(Log, TEXT("AUTH HANDLER: Sending auth result to user %s with flag success? %d"), *SteamId->ToString(), AuthStatusResult)
248 Возвращает AuthStatusResult
```

<a id="sym-555745"></a>

## FSteamAuthHandlerComponent::SendPacket

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.cpp, строка 251 · function

```
void FSteamAuthHandlerComponent::SendPacket(FBitWriter & OutboundPacket)
```

AST · строки 251–275

```
253 Ветка препроцессора — #if !UE_BUILD_SHIPPING
254   Если (AuthInterface->bBadWrite)
256     Вызывает OutboundPacket.SetError()
259   Если (AuthInterface->bDropAll)
261     Завершает вызов без значения
264   Если (AuthInterface->bRandomDrop && FMath::RandBool() == false)
266     Вызывает UE_LOG_ONLINE(Warning, TEXT("AUTH HANDLER: Random packet was dropped!"))
267     Завершает вызов без значения
271 Объявляет — FOutPacketTraits Traits;
273 Вызывает Handler->SendHandlerPacket(this, OutboundPacket, Traits)
274 Записывает в LastTimestamp значение FPlatformTime::Seconds()
```

<a id="sym-555746"></a>

## FSteamAuthHandlerComponent::RequestResend

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.cpp, строка 277 · function

```
void FSteamAuthHandlerComponent::RequestResend()
```

AST · строки 277–290

```
279 Объявляет — FBitWriter ResendWriter(sizeof(FSteamAuthInfoData) * 8 + 1);
280 Объявляет — FSteamAuthInfoData ResendingPacket;
282 Вызывает ResendWriter.WriteBit(1)
285 Записывает в ResendingPacket.Type значение (Handler->Mode == UE::Handler::Mode::Server) ? ESteamAuthMsgType::ResendKey : ESteamAuthMsgType::ResendResult
288 Операция — ResendWriter << ResendingPacket
289 Вызывает SendPacket(ResendWriter)
```

<a id="sym-555747"></a>

## FSteamAuthHandlerComponent::IsValid

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.cpp, строка 292 · function

```
bool FSteamAuthHandlerComponent::IsValid() const
```

AST · строки 292–295

```
294 Возвращает bIsEnabled
```

<a id="sym-555748"></a>

## FSteamAuthHandlerComponent::Incoming

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.cpp, строка 297 · function

```
void FSteamAuthHandlerComponent::Incoming(FBitReader & Packet)
```

AST · строки 297–398

```
299 Объявляет — bool bForSteamAuth = !!Packet.ReadBit() && !Packet.IsError();
300 Если (!bIsEnabled || !AuthInterface.IsValid() || !bForSteamAuth)
302   Завершает вызов без значения
305 Ветка препроцессора — #if !UE_BUILD_SHIPPING
306   Если (AuthInterface->bDropAll)
308     Вызывает Packet.SetError()
309     Завершает вызов без значения
314 Объявляет — FBitReaderMark PacketMarker(Packet);
315 Объявляет — FSteamAuthInfoData Header;
318 Операция — Packet << Header
320 Если (Packet.IsError())
322   Вызывает UE_LOG_ONLINE(Error, TEXT("AUTH HANDLER: Incoming steam auth packet could not be properly serialized."))
323   Завершает вызов без значения
327 Вызывает PacketMarker.Pop(Packet)
329 Если (State == ESteamAuthHandlerState::WaitingForKey && Header.Type == ESteamAuthMsgType::Auth)
331   Объявляет — FSteamAuthUserData AuthData;
332   Операция — Packet << AuthData
334   Если (Packet.IsError())
337     Вызывает UE_LOG_ONLINE(Warning, TEXT("AUTH HANDLER: Packet was marked as error after serializing"))
338     Завершает вызов без значения
341   Записывает в SteamId значение AuthData.SteamId
342   Если (!SteamId->IsValid())
344     Вызывает UE_LOG_ONLINE(Error, TEXT("AUTH HANDLER: Got an invalid steamid"))
345     Вызывает AuthInterface->ExecuteResultDelegate(*SteamId, false, ESteamAuthResponseCode::NotConnectedToSteam)
346     Вызывает Packet.SetError()
347     Завершает вызов без значения
350   Объявляет — FOnlineAuthSteam::SharedAuthUserSteamPtr TargetUser = AuthInterface->GetOrCreateUser(*SteamId);
351   Если (!TargetUser.IsValid())
353     Вызывает UE_LOG_ONLINE(Error, TEXT("AUTH HANDLER: Could not create user listing for %s"), *SteamId->ToString())
354     Вызывает AuthInterface->ExecuteResultDelegate(*SteamId, false, ESteamAuthResponseCode::FailedToCreateUser)
355     Вызывает Packet.SetError()
356     Завершает вызов без значения
359   Вызывает TargetUser->SetKey(AuthData.AuthKey)
361   Если (!SendAuthResult())
363     Вызывает AuthInterface->MarkPlayerForKick(*SteamId)
366   Вызывает SetComponentReady()
368 Иначе
368   Если (State == ESteamAuthHandlerState::SentAuthKey)
370     Если (Header.Type == ESteamAuthMsgType::Result)
372       Объявляет — FSteamAuthResult AuthResult;
373       Операция — Packet << AuthResult
375       Вызывает UE_LOG_ONLINE(Verbose, TEXT("AUTH HANDLER: Got result from server, was success? %d"), AuthResult.bWasSuccess)
377       Вызывает SetComponentReady()
379     Иначе
379       Если (Header.Type == ESteamAuthMsgType::ResendKey)
381         Вызывает UE_LOG_ONLINE(Log, TEXT("AUTH HANDLER: Server requested us to resend our key."))
382         Вызывает SendAuthKey(false)
385   Иначе
385     Если (Handler && Handler->Mode == UE::Handler::Mode::Server && Header.Type == ESteamAuthMsgType::ResendResult)
387       Если (State == ESteamAuthHandlerState::Initialized)
389         Вызывает UE_LOG_ONLINE(Log, TEXT("AUTH HANDLER: Got request from %s to resend result"), *SteamId->ToString())
390         Вызывает SendAuthResult()
392       Иначе
394         Вызывает UE_LOG_ONLINE(Warning, TEXT("AUTH HANDLER: User has not sent ticket and requesting results."))
395         Вызывает RequestResend()
```

<a id="sym-555749"></a>

## FSteamAuthHandlerComponent::Outgoing

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.cpp, строка 400 · function

```
void FSteamAuthHandlerComponent::Outgoing(FBitWriter & Packet,FOutPacketTraits & Traits)
```

AST · строки 400–417

```
402 Ветка препроцессора — #if !UE_BUILD_SHIPPING
403   Если (AuthInterface.IsValid() && AuthInterface->bDropAll)
405     Вызывает Packet.SetError()
406     Завершает вызов без значения
410 Объявляет — FBitWriter NewPacket(Packet.GetNumBits() + 1, true);
413 Вызывает NewPacket.WriteBit(0)
414 Вызывает NewPacket.SerializeBits(Packet.GetData(), Packet.GetNumBits())
416 Записывает в Packet значение MoveTemp(NewPacket)
```

<a id="sym-555750"></a>

## FSteamAuthHandlerComponent::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.cpp, строка 419 · function

```
void FSteamAuthHandlerComponent::Tick(float DeltaTime)
```

AST · строки 419–433

```
423 Если (!bIsEnabled || State == ESteamAuthHandlerState::Initialized || !Handler)
425   Завершает вызов без значения
428 Объявляет — float CurTime = FPlatformTime::Seconds();
429 Если (LastTimestamp != 0.0 && CurTime - LastTimestamp > 2.0f)
431   Вызывает RequestResend()
```

<a id="sym-555751"></a>

## FSteamAuthHandlerComponent::GetReservedPacketBits

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.cpp, строка 435 · function

```
int32 FSteamAuthHandlerComponent::GetReservedPacketBits() const
```

AST · строки 435–439

```
438 Возвращает 1
```

<a id="sym-555752"></a>

## FSteamAuthHandlerComponent::SetComponentReady

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.cpp, строка 441 · function

```
void FSteamAuthHandlerComponent::SetComponentReady()
```

AST · строки 441–448

```
443 Если (State != ESteamAuthHandlerState::Initialized)
445   Вызывает SetState(ESteamAuthHandlerState::Initialized)
446   Вызывает Initialized()
```

<a id="sym-555753"></a>

## FSteamAuthHandlerComponent::SupportsParallelConnectionOutgoing

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.cpp, строка 450 · function

```
bool FSteamAuthHandlerComponent::SupportsParallelConnectionOutgoing() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 450–453

```
452 Возвращает true
```

<a id="sym-555754"></a>

## USteamAuthComponentModuleInterface::USteamAuthComponentModuleInterface

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.cpp, строка 456 · function

```
USteamAuthComponentModuleInterface::USteamAuthComponentModuleInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 456–459

```
457 Инициализирует — : Super(ObjectInitializer)
458 Пустое тело функции.
```

<a id="sym-555755"></a>

## USteamAuthComponentModuleInterface::CreateComponentInstance

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.cpp, строка 461 · function

```
TSharedPtr<HandlerComponent> USteamAuthComponentModuleInterface::CreateComponentInstance(FString & Options)
```

Возвращает результат MakeShareable с аргументами new FSteamAuthHandlerComponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 461–464

```
463 Возвращает MakeShareable(new FSteamAuthHandlerComponent)
```

<a id="sym-555756"></a>

## FSteamAuthHandlerComponent::FSteamAuthHandlerComponent

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.h, строка 18 · prototype

```
FSteamAuthHandlerComponent::FSteamAuthHandlerComponent()
```

[Разбор связанной реализации](symbols-0556.md#sym-555738)

<a id="sym-555757"></a>

## FSteamAuthHandlerComponent::~FSteamAuthHandlerComponent

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.h, строка 19 · prototype

```
FSteamAuthHandlerComponent::~FSteamAuthHandlerComponent()
```

[Разбор связанной реализации](symbols-0556.md#sym-555739)

<a id="sym-555758"></a>

## FSteamAuthHandlerComponent::CountBytes

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.h, строка 20 · prototype

```
void FSteamAuthHandlerComponent::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-0556.md#sym-555740)

<a id="sym-555759"></a>

## FSteamAuthHandlerComponent::Initialize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.h, строка 21 · prototype

```
void FSteamAuthHandlerComponent::Initialize()
```

[Разбор связанной реализации](symbols-0556.md#sym-555741)

<a id="sym-555760"></a>

## FSteamAuthHandlerComponent::NotifyHandshakeBegin

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.h, строка 22 · prototype

```
void FSteamAuthHandlerComponent::NotifyHandshakeBegin()
```

[Разбор связанной реализации](symbols-0556.md#sym-555742)

<a id="sym-555761"></a>

## FSteamAuthHandlerComponent::IsValid

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.h, строка 24 · prototype

```
bool FSteamAuthHandlerComponent::IsValid() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555747)

<a id="sym-555762"></a>

## FSteamAuthHandlerComponent::Incoming

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.h, строка 26 · prototype

```
void FSteamAuthHandlerComponent::Incoming(FBitReader & Packet)
```

[Разбор связанной реализации](symbols-0556.md#sym-555748)

<a id="sym-555763"></a>

## FSteamAuthHandlerComponent::Outgoing

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.h, строка 27 · prototype

```
void FSteamAuthHandlerComponent::Outgoing(FBitWriter & Packet,FOutPacketTraits & Traits)
```

[Разбор связанной реализации](symbols-0556.md#sym-555749)

<a id="sym-555764"></a>

## FSteamAuthHandlerComponent::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.h, строка 29 · prototype

```
void FSteamAuthHandlerComponent::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0556.md#sym-555750)

<a id="sym-555765"></a>

## FSteamAuthHandlerComponent::GetReservedPacketBits

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.h, строка 31 · prototype

```
int32 FSteamAuthHandlerComponent::GetReservedPacketBits() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555751)

<a id="sym-555766"></a>

## FSteamAuthHandlerComponent::SupportsParallelConnectionOutgoing

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.h, строка 33 · prototype

```
bool FSteamAuthHandlerComponent::SupportsParallelConnectionOutgoing() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555753)

<a id="sym-555767"></a>

## FSteamAuthHandlerComponent::SetState

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.h, строка 44 · function

```
void FSteamAuthHandlerComponent::SetState(ESteamAuthHandlerState NewState)
```

Выполняет присваивание State из NewState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–44

```
44 Записывает в State значение NewState
```

<a id="sym-555768"></a>

## FSteamAuthHandlerComponent::SetComponentReady

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.h, строка 45 · prototype

```
void FSteamAuthHandlerComponent::SetComponentReady()
```

[Разбор связанной реализации](symbols-0556.md#sym-555752)

<a id="sym-555769"></a>

## FSteamAuthHandlerComponent::SendAuthKey

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.h, строка 46 · prototype

```
void FSteamAuthHandlerComponent::SendAuthKey(bool bGenerateNewKey)
```

[Разбор связанной реализации](symbols-0556.md#sym-555743)

<a id="sym-555770"></a>

## FSteamAuthHandlerComponent::SendAuthResult

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.h, строка 47 · prototype

```
bool FSteamAuthHandlerComponent::SendAuthResult()
```

[Разбор связанной реализации](symbols-0556.md#sym-555744)

<a id="sym-555771"></a>

## FSteamAuthHandlerComponent::SendPacket

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.h, строка 48 · prototype

```
void FSteamAuthHandlerComponent::SendPacket(FBitWriter & OutboundPacket)
```

[Разбор связанной реализации](symbols-0556.md#sym-555745)

<a id="sym-555772"></a>

## FSteamAuthHandlerComponent::RequestResend

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.h, строка 49 · prototype

```
void FSteamAuthHandlerComponent::RequestResend()
```

[Разбор связанной реализации](symbols-0556.md#sym-555746)

<a id="sym-555773"></a>

## USteamAuthComponentModuleInterface::CreateComponentInstance

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthHandlerSteam.h, строка 69 · prototype

```
TSharedPtr<HandlerComponent> USteamAuthComponentModuleInterface::CreateComponentInstance(FString & Options)
```

[Разбор связанной реализации](symbols-0556.md#sym-555755)

<a id="sym-555774"></a>

## FOnlineAuthSteam::FOnlineAuthSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.cpp, строка 27 · function

```
FOnlineAuthSteam::FOnlineAuthSteam(FOnlineSubsystemSteam * InSubsystem,FOnlineAuthSteamUtilsPtr InAuthUtils)
```

AST с фрагментами · строки 27–70

```
27 Инициализирует — : SteamUserPtr(SteamUser()), SteamServerPtr(SteamGameServer()), SteamSubsystem(InSubsystem), AuthUtils(InAuthUtils), bEnabled(false), bBadKey(false), bReuseKey(false), bBadWrite(false), bDropAll(false), bRandomDrop(false), bNeverSendKey(false), bSendBadId(false)
42 Ветка препроцессора — #if WITH_ENGINE
43   Объявляет — const FString SteamModuleName(TEXT("SteamAuthComponentModuleInterface"));
44   Если (!PacketHandler::DoesAnyProfileHaveComponent(SteamModuleName))
47     Объявляет — TArray<FString> ComponentList;
48     Вызывает GConfig->GetArray(TEXT("PacketHandlerComponents"), TEXT("Components"), ComponentList, GEngineIni)
51     Перебор — for (FString CompStr : ComponentList)
53       Если (CompStr.Contains(SteamModuleName))
55         Записывает в bEnabled значение true
56         Выходит из ближайшего цикла или switch — break;
60   Фрагмент с неоднозначным синтаксисом — else
63 Записывает в bEnabled значение true
66 Если (bEnabled)
68   Вызывает UE_LOG_ONLINE(Log, TEXT("AUTH: Steam Auth Enabled"))
```

<a id="sym-555775"></a>

## FOnlineAuthSteam::FOnlineAuthSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.cpp, строка 72 · function

```
FOnlineAuthSteam::FOnlineAuthSteam()
```

AST · строки 72–86

```
72 Инициализирует — : SteamUserPtr(nullptr), SteamServerPtr(nullptr), SteamSubsystem(nullptr), AuthUtils(nullptr), bEnabled(false), bBadKey(false), bReuseKey(false), bBadWrite(false), bDropAll(false), bRandomDrop(false), bNeverSendKey(false), bSendBadId(false)
85 Пустое тело функции.
```

<a id="sym-555776"></a>

## FOnlineAuthSteam::~FOnlineAuthSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.cpp, строка 88 · function

```
FOnlineAuthSteam::~FOnlineAuthSteam()
```

Передаёт управление RevokeAllTickets без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает RevokeAllTickets()
```

<a id="sym-555777"></a>

## FOnlineAuthSteam::GetMaxTicketSizeInBytes

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.cpp, строка 93 · function

```
uint32 FOnlineAuthSteam::GetMaxTicketSizeInBytes()
```

AST · строки 93–96

```
95 Возвращает STEAM_AUTH_MAX_TICKET_LENGTH_IN_BYTES
```

<a id="sym-555778"></a>

## FOnlineAuthSteam::GetAuthTicket

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.cpp, строка 98 · function

```
FString FOnlineAuthSteam::GetAuthTicket(uint32 & AuthTokenHandle)
```

AST · строки 98–120

```
100 Объявляет — FString ResultToken;
101 Записывает в AuthTokenHandle значение k_HAuthTicketInvalid
103 Если (SteamUserPtr != nullptr && SteamUserPtr->BLoggedOn())
105   Объявляет — uint8 AuthToken[STEAM_AUTH_MAX_TICKET_LENGTH_IN_BYTES];
106   Объявляет — uint32 AuthTokenSize = 0;
107   Записывает в AuthTokenHandle значение SteamUserPtr->GetAuthSessionTicket(AuthToken, UE_ARRAY_COUNT(AuthToken), &AuthTokenSize, nullptr)
108   Если (AuthTokenHandle != k_HAuthTicketInvalid && AuthTokenSize > 0)
110     Записывает в ResultToken значение BytesToHex(AuthToken, AuthTokenSize)
111     Вызывает SteamTicketHandles.AddUnique(AuthTokenHandle)
112     Вызывает UE_LOG_ONLINE(Verbose, TEXT("AUTH: Generated steam authticket %s handle %d"), OSS_REDACT(*ResultToken), AuthTokenHandle)
114   Иначе
116     Вызывает UE_LOG_ONLINE(Warning, TEXT("AUTH: Failed to create Steam auth session ticket"))
119 Возвращает ResultToken
```

<a id="sym-555779"></a>

## FOnlineAuthSteam::GetAuthTicketForWebApi

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.cpp, строка 122 · function

```
void FOnlineAuthSteam::GetAuthTicketForWebApi(const FString & RemoteServiceIdentity,FOnGetAuthTicketForWebApiCompleteDelegate CompletionDelegate)
```

AST · строки 122–134

```
124 Если (SteamUserPtr != NULL && SteamUserPtr->BLoggedOn())
126   Объявляет — HAuthTicket TicketHandle = SteamUserPtr->GetAuthTicketForWebApi((const char*)StringCast<UTF8CHAR>(*RemoteServiceIdentity).Get());
127   Вызывает ActiveAuthTicketForWebApiRequests.Emplace(TicketHandle, CompletionDelegate)
129 Иначе
131   Вызывает UE_LOG_ONLINE(Warning, TEXT("AUTH: Failed to get Steam auth ticket for web api"))
132   Вызывает CompletionDelegate.ExecuteIfBound(k_HAuthTicketInvalid, TEXT(""))
```

<a id="sym-555780"></a>

## FOnlineAuthSteam::GetUser

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.cpp, строка 136 · function

```
FOnlineAuthSteam::SharedAuthUserSteamPtr FOnlineAuthSteam::GetUser(const FUniqueNetId & InUserId)
```

AST · строки 136–147

```
138 Если (SharedAuthUserSteamPtr* AuthUserPtr = AuthUsers.Find(InUserId.AsShared()))
140   Возвращает *AuthUserPtr
142 Иначе
144   Вызывает UE_LOG_ONLINE(Warning, TEXT("AUTH: Trying to fetch user %s entry but the user does not exist"), *InUserId.ToString())
145   Возвращает nullptr
```

<a id="sym-555781"></a>

## FOnlineAuthSteam::GetOrCreateUser

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.cpp, строка 149 · function

```
FOnlineAuthSteam::SharedAuthUserSteamPtr FOnlineAuthSteam::GetOrCreateUser(const FUniqueNetId & InUserId)
```

AST · строки 149–159

```
151 Если (SharedAuthUserSteamPtr* AuthUserPtr = AuthUsers.Find(InUserId.AsShared()))
153   Возвращает *AuthUserPtr
156 Объявляет — SharedAuthUserSteamPtr AuthUserPtr = MakeShareable(new FSteamAuthUser);
157 Вызывает AuthUsers.Add(InUserId.AsShared(), AuthUserPtr)
158 Возвращает AuthUserPtr
```

<a id="sym-555782"></a>

## FOnlineAuthSteam::AuthenticateUser

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.cpp, строка 161 · function

```
bool FOnlineAuthSteam::AuthenticateUser(const FUniqueNetId & InUserId)
```

AST · строки 161–254

```
163 Объявляет — const FUniqueNetIdSteam& SteamUserId = FUniqueNetIdSteam::Cast(InUserId);
164 Если (SteamUserId.IsValid() && bEnabled)
167   Объявляет — SharedAuthUserSteamPtr TargetUser = GetOrCreateUser(SteamUserId);
170   Если (EnumHasAnyFlags(TargetUser->Status, ESteamAuthStatus::HasOrIsPendingAuth))
172     Вызывает UE_LOG_ONLINE(Log, TEXT("AUTH: The user %s has authenticated or is currently authenticating. Skipping reauth"), *InUserId.ToString())
173     Возвращает true
177   Если (EnumHasAnyFlags(TargetUser->Status, ESteamAuthStatus::FailKick))
179     Возвращает false
183   Если (TargetUser->RecvTicket.IsEmpty())
185     Вызывает UE_LOG_ONLINE(Warning, TEXT("AUTH: Ticket from user %s is empty"), *InUserId.ToString())
186     Обновляет TargetUser->Status операцией |= с ESteamAuthStatus::AuthFail
187     Возвращает false
191   Если (TargetUser->RecvTicket.Len() > STEAM_AUTH_MAX_TICKET_LENGTH_IN_BYTES)
193     Вызывает UE_LOG_ONLINE(Warning, TEXT("AUTH: Ticket from user is over max size of ticket length"))
194     Обновляет TargetUser->Status операцией |= с ESteamAuthStatus::AuthFail
195     Возвращает false
199   Цикл — for (int32 i = 0; i < TargetUser->RecvTicket.Len(); ++i)
201     Если (!CheckTCharIsHex(TargetUser->RecvTicket.GetCharArray()[i]))
203       Вызывает UE_LOG_ONLINE(Warning, TEXT("AUTH: Ticket from user is not stored in hex!"))
204       Обновляет TargetUser->Status операцией |= с ESteamAuthStatus::AuthFail
205       Возвращает false
209   Объявляет — uint8 AuthTokenRaw[STEAM_AUTH_MAX_TICKET_LENGTH_IN_BYTES];
210   Объявляет — int32 TicketSize = HexToBytes(TargetUser->RecvTicket, AuthTokenRaw);
211   Объявляет — CSteamID UserCSteamId = SteamUserId;
213   Если (IsRunningDedicatedServer())
215     Вызывает check(SteamServerPtr != nullptr)
219     Объявляет — EBeginAuthSessionResult Result = SteamServerPtr->BeginAuthSession(AuthTokenRaw, TicketSize, UserCSteamId);
220     Если (Result == k_EBeginAuthSessionResultOK)
222       Вызывает UE_LOG_ONLINE(Verbose, TEXT("AUTH: Steam user authentication task started for %s successfully"), *InUserId.ToString())
223       Обновляет TargetUser->Status операцией |= с ESteamAuthStatus::ValidationStarted
224       Возвращает true
226     Иначе
228       Вызывает UE_LOG_ONLINE(Warning, TEXT("AUTH: User %s failed authentication %d"), *InUserId.ToString(), (int32)Result)
229       Обновляет TargetUser->Status операцией |= с ESteamAuthStatus::AuthFail
232   Иначе
234     Вызывает check(SteamUserPtr != nullptr)
235     Объявляет — EBeginAuthSessionResult Result = SteamUserPtr->BeginAuthSession(AuthTokenRaw, TicketSize, UserCSteamId);
236     Если (Result == k_EBeginAuthSessionResultOK)
238       Вызывает UE_LOG_ONLINE(Verbose, TEXT("AUTH: Steam user authentication task started for %s successfully"), *InUserId.ToString())
239       Обновляет TargetUser->Status операцией |= с ESteamAuthStatus::ValidationStarted
240       Возвращает true
242     Иначе
244       Вызывает UE_LOG_ONLINE(Warning, TEXT("AUTH: User %s failed authentication %d"), *InUserId.ToString(), (int32)Result)
245       Обновляет TargetUser->Status операцией |= с ESteamAuthStatus::AuthFail
249 Иначе
249   Если (bEnabled)
251     Вызывает UE_LOG_ONLINE(Warning, TEXT("AUTH: UserId was invalid!"))
253 Возвращает false
```

<a id="sym-555783"></a>

## FOnlineAuthSteam::EndAuthentication

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.cpp, строка 256 · function

```
void FOnlineAuthSteam::EndAuthentication(const FUniqueNetId & InUserId)
```

AST · строки 256–274

```
258 Объявляет — const FUniqueNetIdSteam& SteamId = FUniqueNetIdSteam::Cast(InUserId);
259 Если (SteamId.IsValid())
261   Объявляет — CSteamID UserCSteamId = CSteamID(*(uint64*)SteamId.GetBytes());
262   Если (IsRunningDedicatedServer())
264     Вызывает check(SteamServerPtr != nullptr)
265     Вызывает SteamServerPtr->EndAuthSession(UserCSteamId)
267   Иначе
269     Вызывает check(SteamUserPtr != nullptr)
270     Вызывает SteamUserPtr->EndAuthSession(UserCSteamId)
272   Вызывает UE_LOG_ONLINE(Verbose, TEXT("AUTH: Ended authentication with %s"), *SteamId.ToString())
```

<a id="sym-555784"></a>

## FOnlineAuthSteam::RevokeTicket

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.cpp, строка 276 · function

```
void FOnlineAuthSteam::RevokeTicket(const uint32 & Handle)
```

AST · строки 276–291

```
278 Если (SteamUserPtr != nullptr)
280   Если (SteamTicketHandles.Contains(Handle))
282     Вызывает SteamUserPtr->CancelAuthTicket(Handle)
283     Вызывает SteamTicketHandles.Remove(Handle)
284     Вызывает UE_LOG_ONLINE(Log, TEXT("AUTH: Revoking auth ticket with handle %d"), (int32)Handle)
287 Иначе
289   Вызывает UE_LOG_ONLINE(Warning, TEXT("AUTH: Cannot revoke ticket with handle %d"), (int32)Handle)
```

<a id="sym-555785"></a>

## FOnlineAuthSteam::RevokeAllTickets

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.cpp, строка 293 · function

```
void FOnlineAuthSteam::RevokeAllTickets()
```

AST · строки 293–315

```
295 Вызывает UE_LOG_ONLINE(Log, TEXT("AUTH: Revoking all tickets."))
299 Цикл — for (SteamAuthentications::TIterator Users(AuthUsers); Users; ++Users)
301   Вызывает EndAuthentication(*Users->Key)
305 Если (SteamUserPtr != nullptr)
307   Цикл — for (int HandleIdx = 0; HandleIdx < SteamTicketHandles.Num(); ++HandleIdx)
309     Вызывает SteamUserPtr->CancelAuthTicket(SteamTicketHandles[HandleIdx])
313 Вызывает SteamTicketHandles.Empty()
314 Вызывает AuthUsers.Empty()
```

<a id="sym-555786"></a>

## FOnlineAuthSteam::MarkPlayerForKick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.cpp, строка 317 · function

```
void FOnlineAuthSteam::MarkPlayerForKick(const FUniqueNetId & InUserId)
```

AST · строки 317–326

```
319 Объявляет — const FUniqueNetIdSteam& SteamId = FUniqueNetIdSteam::Cast(InUserId);
320 Объявляет — SharedAuthUserSteamPtr TargetUser = GetUser(SteamId);
321 Если (TargetUser.IsValid())
323   Обновляет TargetUser->Status операцией |= с ESteamAuthStatus::AuthFail
324   Вызывает UE_LOG_ONLINE(Log, TEXT("AUTH: Marking %s for kick"), *InUserId.ToString())
```

<a id="sym-555787"></a>

## FOnlineAuthSteam::KickPlayer

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.cpp, строка 328 · function

```
bool FOnlineAuthSteam::KickPlayer(const FUniqueNetId & InUserId,bool bSuppressFailure)
```

AST · строки 328–393

```
330 Ветка препроцессора — #if WITH_ENGINE
331   Объявляет — bool bKickSuccess = false;
332   Объявляет — const FUniqueNetIdSteam& SteamId = FUniqueNetIdSteam::Cast(InUserId);
333   Объявляет — UWorld* World = (SteamSubsystem != nullptr) ? GetWorldForOnline(SteamSubsystem->GetInstanceName()) : nullptr;
335   Если (SteamUserPtr != nullptr && SteamUserPtr->GetSteamID() == SteamId)
337     Если (!bSuppressFailure)
339       Вызывает UE_LOG_ONLINE(Warning, TEXT("AUTH: Cannot kick ourselves!"))
341     Возвращает false
345   Если (AuthUtils.IsValid() && AuthUtils->OverrideFailureDelegate.IsBound())
347     Вызывает AuthUtils->OverrideFailureDelegate.Execute(InUserId)
348     Вызывает RemoveUser(InUserId)
349     Возвращает true
352   Если (World)
354     Объявляет — AGameModeBase* GameMode = World->GetAuthGameMode();
355     Если (GameMode == nullptr || GameMode->GameSession == nullptr)
357       Если (!bSuppressFailure)
359         Вызывает UE_LOG_ONLINE(Warning, TEXT("AUTH: Cannot kick player %s as we do not have a gamemode or session"), *InUserId.ToString())
361       Возвращает false
364     Цикл — for (FConstPlayerControllerIterator Itr = World->GetPlayerControllerIterator(); Itr; ++Itr)
366       Объявляет — APlayerController* PC = Itr->Get();
367       Если (PC && PC->PlayerState != nullptr && PC->PlayerState->GetUniqueId().IsValid() && *(PC->PlayerState->GetUniqueId().GetUniqueNetId()) == InUserId)
370         Объявляет — const FText AuthKickReason = NSLOCTEXT("NetworkErrors", "HostClosedConnection", "Host closed the connection.");
371         Записывает в bKickSuccess значение GameMode->GameSession->KickPlayer(PC, AuthKickReason)
372         Выходит из ближайшего цикла или switch — break;
379   Если (bKickSuccess)
381     Вызывает UE_LOG_ONLINE(Log, TEXT("AUTH: Successfully kicked player %s"), *InUserId.ToString())
382     Вызывает RemoveUser(InUserId)
384   Иначе
384     Если (!bSuppressFailure)
386       Вызывает UE_LOG_ONLINE(Warning, TEXT("AUTH: Was not able to kick player %s Valid world: %d."), *InUserId.ToString(), (World != nullptr))
389   Возвращает bKickSuccess
390   Ветка препроцессора — #else
391     Возвращает false
```

<a id="sym-555788"></a>

## FOnlineAuthSteam::RemoveUser

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.cpp, строка 395 · function

```
void FOnlineAuthSteam::RemoveUser(const FUniqueNetId & TargetUser)
```

AST · строки 395–408

```
397 Если (!IsServer() || !bEnabled)
399   Завершает вызов без значения
402 Если (AuthUsers.Contains(TargetUser.AsShared()))
404   Вызывает UE_LOG_ONLINE(Verbose, TEXT("AUTH: Removing user %s"), *TargetUser.ToString())
405   Вызывает EndAuthentication(TargetUser)
406   Вызывает AuthUsers.Remove(TargetUser.AsShared())
```

<a id="sym-555789"></a>

## FOnlineAuthSteam::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.cpp, строка 410 · function

```
bool FOnlineAuthSteam::Tick(float DeltaTime)
```

AST · строки 410–439

```
412 Если (!bEnabled || !IsServer())
414   Возвращает true
418 Цикл — for (SteamAuthentications::TIterator It(AuthUsers); It; ++It)
420   Если (It->Value.IsValid())
422     Объявляет — SharedAuthUserSteamPtr CurUser = It->Value;
423     Объявляет — const FUniqueNetId& CurUserId = *It->Key;
426     Если (EnumHasAnyFlags(CurUser->Status, ESteamAuthStatus::FailKick))
428       Если (KickPlayer(CurUserId, EnumHasAnyFlags(CurUser->Status, ESteamAuthStatus::KickUser)))
431         Возвращает true
433       Обновляет CurUser->Status операцией |= с ESteamAuthStatus::KickUser
438 Возвращает true
```

<a id="sym-555790"></a>

## FOnlineAuthSteam::Exec

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.cpp, строка 441 · function

```
bool FOnlineAuthSteam::Exec(const TCHAR * Cmd)
```

AST · строки 441–516

```
443 Ветка препроцессора — #if UE_BUILD_SHIPPING
444   Возвращает false
445   Ветка препроцессора — #else
446     Объявляет — bool bWasHandled = false;
447     Если (FParse::Command(&Cmd, TEXT("BADKEY")))
449       Записывает в bWasHandled значение true
450       Записывает в bBadKey значение !bBadKey
451       Вызывает UE_LOG_ONLINE(Warning, TEXT("AUTH: Set send only bad auth keys flag to %d"), bBadKey)
453     Иначе
453       Если (FParse::Command(&Cmd, TEXT("BADWRITES")))
455         Записывает в bWasHandled значение true
456         Записывает в bBadWrite значение !bBadWrite
457         Вызывает UE_LOG_ONLINE(Warning, TEXT("AUTH: Set bad writes flag to %d"), bBadWrite)
459       Иначе
459         Если (FParse::Command(&Cmd, TEXT("SENDBADID")))
461           Записывает в bWasHandled значение true
462           Записывает в bSendBadId значение !bSendBadId
463           Вызывает UE_LOG_ONLINE(Warning, TEXT("AUTH: Set send bad id flag to %d"), bSendBadId)
465         Иначе
465           Если (FParse::Command(&Cmd, TEXT("NEVERSENDKEY")))
467             Записывает в bWasHandled значение true
468             Записывает в bNeverSendKey значение !bNeverSendKey
469             Вызывает UE_LOG_ONLINE(Warning, TEXT("AUTH: Set block key send flag to %d"), bNeverSendKey)
471           Иначе
471             Если (FParse::Command(&Cmd, TEXT("REUSEKEY")))
473               Записывает в bWasHandled значение true
474               Записывает в bReuseKey значение !bReuseKey
475               Вызывает UE_LOG_ONLINE(Warning, TEXT("AUTH: Set reuse auth key flag to %d"), bReuseKey)
477             Иначе
477               Если (FParse::Command(&Cmd, TEXT("DROPALL")))
479                 Записывает в bWasHandled значение true
480                 Записывает в bDropAll значение !bDropAll
481                 Вызывает UE_LOG_ONLINE(Warning, TEXT("AUTH: Set drop all packets flag to %d"), bDropAll)
483               Иначе
483                 Если (FParse::Command(&Cmd, TEXT("DROPRANDOM")))
485                   Записывает в bWasHandled значение true
486                   Записывает в bRandomDrop значение !bRandomDrop
487                   Вызывает UE_LOG_ONLINE(Warning, TEXT("AUTH: Set drop random packets flag to %d"), bRandomDrop)
489                 Иначе
489                   Если (FParse::Command(&Cmd, TEXT("ENABLE")))
491                     Записывает в bWasHandled значение true
492                     Записывает в bEnabled значение true
493                     Вызывает UE_LOG_ONLINE(Warning, TEXT("AUTH: Enabling the Auth Interface"))
495                   Иначе
495                     Если (FParse::Command(&Cmd, TEXT("DISABLE")))
497                       Записывает в bWasHandled значение true
498                       Записывает в bEnabled значение false
499                       Вызывает UE_LOG_ONLINE(Warning, TEXT("AUTH: Disabling the Auth Interface"))
501                     Иначе
501                       Если (FParse::Command(&Cmd, TEXT("FREEALLKEYS")))
503                         Записывает в bWasHandled значение true
504                         Вызывает UE_LOG_ONLINE(Warning, TEXT("AUTH: Freeing all keys."))
505                         Вызывает RevokeAllTickets()
507                       Иначе
507                         Если (FParse::Command(&Cmd, TEXT("RESET")))
509                           Записывает в bEnabled значение bWasHandled = true
510                           Записывает в bSendBadId значение bNeverSendKey = bRandomDrop = bBadKey = bBadWrite = bDropAll = bReuseKey = false
511                           Вызывает UE_LOG_ONLINE(Warning, TEXT("AUTH: Reset all cheats."))
514     Возвращает bWasHandled
```

<a id="sym-555791"></a>

## FOnlineAuthSteam::OnGetTicketForWebResponse

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.cpp, строка 518 · function

```
void FOnlineAuthSteam::OnGetTicketForWebResponse(uint32 AuthTicketHandle,const FString & ResultToken)
```

AST · строки 518–529

```
520 Объявляет — FOnGetAuthTicketForWebApiCompleteDelegate Delegate;
521 Если (ActiveAuthTicketForWebApiRequests.RemoveAndCopyValue(AuthTicketHandle, Delegate))
523   Вызывает Delegate.ExecuteIfBound(AuthTicketHandle, ResultToken)
525 Иначе
527   Вызывает UE_LOG_ONLINE(Warning, TEXT("AUTH: Unexpected TicketForWebResponse."))
```

<a id="sym-555792"></a>

## FOnlineAuthSteam::OnAuthResult

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.cpp, строка 531 · function

```
void FOnlineAuthSteam::OnAuthResult(const FUniqueNetId & TargetId,int32 Response)
```

AST · строки 531–569

```
533 Если (!bEnabled)
535   Завершает вызов без значения
538 Объявляет — const FUniqueNetIdSteam& SteamId = FUniqueNetIdSteam::Cast(TargetId);
539 Если (!SteamId.IsValid())
541   Вызывает UE_LOG_ONLINE(Warning, TEXT("AUTH: Auth Callback cannot process invalid users!"))
542   Завершает вызов без значения
545 Объявляет — bool bDidAuthSucceed = (Response == k_EAuthSessionResponseOK);
546 Объявляет — SharedAuthUserSteamPtr TargetUser = GetUser(TargetId);
547 Если (!TargetUser.IsValid())
550   Вызывает UE_LOG_ONLINE(Warning, TEXT("AUTH: Could not find user data on result callback for %s, were they were recently deleted?"), *SteamId.ToString())
552   Завершает вызов без значения
556 Обновляет TargetUser->Status операцией &= с ~ESteamAuthStatus::ValidationStarted
557 Вызывает TargetUser->RecvTicket.Empty()
559 Вызывает UE_LOG_ONLINE(Verbose, TEXT("AUTH: Finished auth with %s. Result ok? %d Response code %d"), *SteamId.ToString(), bDidAuthSucceed, Response)
560 Если (bDidAuthSucceed)
562   Обновляет TargetUser->Status операцией |= с ESteamAuthStatus::AuthSuccess
564 Иначе
566   Обновляет TargetUser->Status операцией |= с ESteamAuthStatus::AuthFail
568 Вызывает ExecuteResultDelegate(SteamId, bDidAuthSucceed, (ESteamAuthResponseCode)Response)
```

<a id="sym-555793"></a>

## FOnlineAuthSteam::ExecuteResultDelegate

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.cpp, строка 571 · function

```
void FOnlineAuthSteam::ExecuteResultDelegate(const FUniqueNetId & TargetId,bool bWasSuccessful,ESteamAuthResponseCode ResponseCode)
```

AST · строки 571–579

```
573 Если (AuthUtils.IsValid())
576   Вызывает AuthUtils->OnAuthenticationResultDelegate.ExecuteIfBound(TargetId, bWasSuccessful)
577   Вызывает AuthUtils->OnAuthenticationResultWithCodeDelegate.ExecuteIfBound(TargetId, bWasSuccessful, ResponseCode)
```

<a id="sym-555794"></a>

## FOnlineAuthSteam::FSteamAuthUser::SetKey

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.cpp, строка 581 · function

```
void FOnlineAuthSteam::FSteamAuthUser::SetKey(const FString & NewKey)
```

Границы Ctags · строки 581–587

```
583 Если (!EnumHasAnyFlags(Status, ESteamAuthStatus::HasOrIsPendingAuth))
585   Записывает в RecvTicket значение NewKey
```

<a id="sym-555795"></a>

## FOnlineAuthUtilsSteam::IsSteamAuthEnabled

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.cpp, строка 590 · function

```
bool FOnlineAuthUtilsSteam::IsSteamAuthEnabled() const
```

AST · строки 590–594

```
592 Объявляет — const FOnlineSubsystemSteam* SteamSub = static_cast<const FOnlineSubsystemSteam*>(IOnlineSubsystem::Get(STEAM_SUBSYSTEM));
593 Возвращает (SteamSub && SteamSub->GetAuthInterface().IsValid() && SteamSub->GetAuthInterface()->IsSessionAuthEnabled())
```

<a id="sym-555796"></a>

## ENUM_CLASS_FLAGS

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.h, строка 28 · prototype

```
ENUM_CLASS_FLAGS(ESteamAuthStatus)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-555797"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.h, строка 36 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnGetAuthTicketForWebApiCompleteDelegate,uint32,const FString &)
```

Явное объявление · строки 36–36

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGetAuthTicketForWebApiCompleteDelegate,uint32,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-555798"></a>

## FOnlineAuthSteam::FSteamAuthUser::FSteamAuthUser

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.h, строка 46 · function

```
FOnlineAuthSteam::FSteamAuthUser::FSteamAuthUser()
```

AST · строки 46–46

```
46 Инициализирует — : Status(ESteamAuthStatus::None)
46 Пустое тело функции.
```

<a id="sym-555799"></a>

## FOnlineAuthSteam::FSteamAuthUser::SetKey

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.h, строка 47 · prototype

```
void FOnlineAuthSteam::FSteamAuthUser::SetKey(const FString & NewKey)
```

[Разбор связанной реализации](symbols-0556.md#sym-555794)

<a id="sym-555800"></a>

## FOnlineAuthSteam::GetUser

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.h, строка 55 · prototype

```
SharedAuthUserSteamPtr FOnlineAuthSteam::GetUser(const FUniqueNetId & InUserId)
```

[Разбор связанной реализации](symbols-0556.md#sym-555780)

<a id="sym-555801"></a>

## FOnlineAuthSteam::GetOrCreateUser

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.h, строка 56 · prototype

```
SharedAuthUserSteamPtr FOnlineAuthSteam::GetOrCreateUser(const FUniqueNetId & InUserId)
```

[Разбор связанной реализации](symbols-0556.md#sym-555781)

<a id="sym-555802"></a>

## FOnlineAuthSteam::AuthenticateUser

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.h, строка 58 · prototype

```
bool FOnlineAuthSteam::AuthenticateUser(const FUniqueNetId & InUserId)
```

[Разбор связанной реализации](symbols-0556.md#sym-555782)

<a id="sym-555803"></a>

## FOnlineAuthSteam::EndAuthentication

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.h, строка 59 · prototype

```
void FOnlineAuthSteam::EndAuthentication(const FUniqueNetId & InUserId)
```

[Разбор связанной реализации](symbols-0556.md#sym-555783)

<a id="sym-555804"></a>

## FOnlineAuthSteam::MarkPlayerForKick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.h, строка 60 · prototype

```
void FOnlineAuthSteam::MarkPlayerForKick(const FUniqueNetId & InUserId)
```

[Разбор связанной реализации](symbols-0556.md#sym-555786)

<a id="sym-555805"></a>

## FOnlineAuthSteam::RevokeTicket

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.h, строка 61 · prototype

```
void FOnlineAuthSteam::RevokeTicket(const uint32 & Handle)
```

[Разбор связанной реализации](symbols-0556.md#sym-555784)

<a id="sym-555806"></a>

## FOnlineAuthSteam::RevokeAllTickets

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.h, строка 62 · prototype

```
void FOnlineAuthSteam::RevokeAllTickets()
```

[Разбор связанной реализации](symbols-0556.md#sym-555785)

<a id="sym-555807"></a>

## FOnlineAuthSteam::RemoveUser

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.h, строка 63 · prototype

```
void FOnlineAuthSteam::RemoveUser(const FUniqueNetId & TargetUser)
```

[Разбор связанной реализации](symbols-0556.md#sym-555788)

<a id="sym-555808"></a>

## FOnlineAuthSteam::GetAuthTicket

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.h, строка 66 · prototype

```
FString FOnlineAuthSteam::GetAuthTicket(uint32 & AuthTokenHandle)
```

[Разбор связанной реализации](symbols-0556.md#sym-555778)

Комментарий исходника

```
Generates Steam auth tickets
```

<a id="sym-555809"></a>

## FOnlineAuthSteam::GetAuthTicketForWebApi

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.h, строка 67 · prototype

```
void FOnlineAuthSteam::GetAuthTicketForWebApi(const FString & RemoteServiceIdentity,FOnGetAuthTicketForWebApiCompleteDelegate CompletionDelegate)
```

[Разбор связанной реализации](symbols-0556.md#sym-555779)

<a id="sym-555810"></a>

## FOnlineAuthSteam::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.h, строка 69 · prototype

```
bool FOnlineAuthSteam::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0556.md#sym-555789)

<a id="sym-555811"></a>

## FOnlineAuthSteam::Exec

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.h, строка 70 · prototype

```
bool FOnlineAuthSteam::Exec(const TCHAR * Cmd)
```

[Разбор связанной реализации](symbols-0556.md#sym-555790)

<a id="sym-555812"></a>

## FOnlineAuthSteam::OnGetTicketForWebResponse

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.h, строка 73 · prototype

```
void FOnlineAuthSteam::OnGetTicketForWebResponse(uint32 AuthTicketHandle,const FString & ResultToken)
```

[Разбор связанной реализации](symbols-0556.md#sym-555791)

Комментарий исходника

```
Callbacks from Steam
```

<a id="sym-555813"></a>

## FOnlineAuthSteam::OnAuthResult

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.h, строка 74 · prototype

```
void FOnlineAuthSteam::OnAuthResult(const FUniqueNetId & TargetId,int32 Response)
```

[Разбор связанной реализации](symbols-0556.md#sym-555792)

<a id="sym-555814"></a>

## FOnlineAuthSteam::ExecuteResultDelegate

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.h, строка 76 · prototype

```
void FOnlineAuthSteam::ExecuteResultDelegate(const FUniqueNetId & TargetId,bool bWasSuccessful,ESteamAuthResponseCode ResponseCode)
```

[Разбор связанной реализации](symbols-0556.md#sym-555793)

<a id="sym-555815"></a>

## FOnlineAuthSteam::IsServer

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.h, строка 85 · function

```
bool FOnlineAuthSteam::IsServer() const
```

AST · строки 85–88

```
87 Возвращает SteamSubsystem != nullptr && SteamSubsystem->IsServer()
```

<a id="sym-555816"></a>

## FOnlineAuthSteam::KickPlayer

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.h, строка 89 · prototype

```
bool FOnlineAuthSteam::KickPlayer(const FUniqueNetId & InUserId,bool bSuppressFailure)
```

[Разбор связанной реализации](symbols-0556.md#sym-555787)

<a id="sym-555817"></a>

## FOnlineAuthSteam::FOnlineAuthSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.h, строка 91 · prototype

```
FOnlineAuthSteam::FOnlineAuthSteam()
```

[Разбор связанной реализации](symbols-0556.md#sym-555775)

<a id="sym-555818"></a>

## FOnlineAuthSteam::IsSessionAuthEnabled

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.h, строка 115 · function

```
bool FOnlineAuthSteam::IsSessionAuthEnabled() const
```

AST · строки 115–115

```
115 Возвращает bEnabled
```

<a id="sym-555819"></a>

## FOnlineAuthSteam::~FOnlineAuthSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.h, строка 118 · prototype

```
FOnlineAuthSteam::~FOnlineAuthSteam()
```

[Разбор связанной реализации](symbols-0556.md#sym-555776)

<a id="sym-555820"></a>

## FOnlineAuthSteam::GetMaxTicketSizeInBytes

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineAuthInterfaceSteam.h, строка 120 · prototype

```
uint32 FOnlineAuthSteam::GetMaxTicketSizeInBytes()
```

[Разбор связанной реализации](symbols-0556.md#sym-555777)

<a id="sym-555821"></a>

## FOnlineAsyncTaskSteamRequestEncryptedAppTicket::FOnlineAsyncTaskSteamRequestEncryptedAppTicket

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineEncryptedAppTicketInterfaceSteam.cpp, строка 33 · function

```
FOnlineAsyncTaskSteamRequestEncryptedAppTicket::FOnlineAsyncTaskSteamRequestEncryptedAppTicket(FOnlineSubsystemSteam * InSteamSubsystem)
```

AST · строки 33–37

```
33 Инициализирует — : FOnlineAsyncTaskSteam(InSteamSubsystem, k_uAPICallInvalid), bInitialized(false)
36 Пустое тело функции.
```

<a id="sym-555822"></a>

## FOnlineAsyncTaskSteamRequestEncryptedAppTicket::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineEncryptedAppTicketInterfaceSteam.cpp, строка 42 · function

```
FString FOnlineAsyncTaskSteamRequestEncryptedAppTicket::ToString() const
```

AST · строки 42–45

```
44 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskSteamRequestEncryptedAppTicket bWasSuccessful: %d"), WasSuccessful())
```

<a id="sym-555823"></a>

## FOnlineAsyncTaskSteamRequestEncryptedAppTicket::SetData

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineEncryptedAppTicketInterfaceSteam.cpp, строка 52 · function

```
void FOnlineAsyncTaskSteamRequestEncryptedAppTicket::SetData(TArray<uint8> && Data)
```

AST · строки 52–55

```
54 Записывает в DataToEncrypt значение MoveTemp(Data)
```

<a id="sym-555824"></a>

## FOnlineAsyncTaskSteamRequestEncryptedAppTicket::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineEncryptedAppTicketInterfaceSteam.cpp, строка 61 · function

```
void FOnlineAsyncTaskSteamRequestEncryptedAppTicket::Tick()
```

AST · строки 61–98

```
63 Если (!bInitialized)
65   Объявляет — ISteamUser* const SteamUserPtr = SteamUser();
66   Если (SteamUserPtr != nullptr)
68     Объявляет — const int SizeOfData = DataToEncrypt.Num();
69     Объявляет — void* const DataPtr = SizeOfData > 0 ? DataToEncrypt.GetData() : nullptr;
70     Записывает в CallbackHandle значение SteamUserPtr->RequestEncryptedAppTicket(DataPtr, SizeOfData)
71     Записывает в bInitialized значение true
75 Если (CallbackHandle != k_uAPICallInvalid)
77   Объявляет — ISteamUtils* SteamUtilsPtr = SteamUtils();
78   Вызывает check(SteamUtilsPtr)
81   Объявляет — bool bFailedCall = false;
82   Записывает в bIsComplete значение SteamUtilsPtr->IsAPICallCompleted(CallbackHandle, &bFailedCall) ? true : false
83   Если (bIsComplete)
85     Объявляет — bool bFailedResult;
87     Объявляет — bool bSuccessCallResult = SteamUtilsPtr->GetAPICallResult(CallbackHandle, &CallbackResults, sizeof(CallbackResults), CallbackResults.k_iCallback, &bFailedResult);
88     Записывает в bWasSuccessful значение (bSuccessCallResult ? true : false) && (!bFailedCall ? true : false) && (!bFailedResult ? true : false)
93 Иначе
95   Записывает в bWasSuccessful значение false
96   Записывает в bIsComplete значение false
```

<a id="sym-555825"></a>

## FOnlineAsyncTaskSteamRequestEncryptedAppTicket::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineEncryptedAppTicketInterfaceSteam.cpp, строка 104 · function

```
void FOnlineAsyncTaskSteamRequestEncryptedAppTicket::Finalize()
```

AST · строки 104–118

```
106 Вызывает FOnlineAsyncTaskSteam::Finalize()
108 Если (CallbackResults.m_eResult != k_EResultOK)
110   Записывает в bWasSuccessful значение false
113 Если (!bWasSuccessful)
115   Вызывает UE_LOG_ONLINE(Warning, TEXT("Failed to obtain encrypted application ticket, result code: %s"), *SteamResultString(CallbackResults.m_eResult))
```

<a id="sym-555826"></a>

## FOnlineAsyncTaskSteamRequestEncryptedAppTicket::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineEncryptedAppTicketInterfaceSteam.cpp, строка 123 · function

```
void FOnlineAsyncTaskSteamRequestEncryptedAppTicket::TriggerDelegates()
```

AST · строки 123–132

```
125 Вызывает FOnlineAsyncTaskSteam::TriggerDelegates()
127 Объявляет — FOnlineEncryptedAppTicketSteamPtr Interface = Subsystem->GetEncryptedAppTicketInterface();
128 Если (Interface.IsValid())
130   Вызывает Interface->OnAPICallComplete(bWasSuccessful, CallbackResults.m_eResult)
```

<a id="sym-555827"></a>

## FOnlineEncryptedAppTicketSteam::FOnlineEncryptedAppTicketSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineEncryptedAppTicketInterfaceSteam.cpp, строка 135 · function

```
FOnlineEncryptedAppTicketSteam::FOnlineEncryptedAppTicketSteam(FOnlineSubsystemSteam * InSubsystem)
```

AST · строки 135–140

```
135 Инициализирует — : FSelfRegisteringExec(), SteamSubsystem(InSubsystem), TicketState(ESteamEncryptedAppTicketState::None)
139 Пустое тело функции.
```

<a id="sym-555828"></a>

## FOnlineEncryptedAppTicketSteam::~FOnlineEncryptedAppTicketSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineEncryptedAppTicketInterfaceSteam.cpp, строка 142 · function

```
FOnlineEncryptedAppTicketSteam::~FOnlineEncryptedAppTicketSteam()
```

Передаёт управление OnEncryptedAppTicketResultDelegate.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает OnEncryptedAppTicketResultDelegate.Clear()
```

<a id="sym-555829"></a>

## FOnlineEncryptedAppTicketSteam::RequestEncryptedAppTicket

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineEncryptedAppTicketInterfaceSteam.cpp, строка 147 · function

```
bool FOnlineEncryptedAppTicketSteam::RequestEncryptedAppTicket(void * DataToEncrypt,int SizeOfDataToEncrypt)
```

AST · строки 147–167

```
150 Если (TicketState == ESteamEncryptedAppTicketState::TicketRequested)
152   Вызывает UE_LOG_ONLINE(Warning, TEXT("Request dropped, prior encrypted application ticket request being processed."))
153   Возвращает false
156 Записывает в TicketState значение ESteamEncryptedAppTicketState::TicketRequested
158 Объявляет — FOnlineAsyncTaskSteamRequestEncryptedAppTicket* NewTask = new FOnlineAsyncTaskSteamRequestEncryptedAppTicket(SteamSubsystem);
159 Если (DataToEncrypt && SizeOfDataToEncrypt > 0)
161   Объявляет — TArray<uint8> Data((uint8*)DataToEncrypt, SizeOfDataToEncrypt);
162   Вызывает NewTask->SetData(MoveTemp(Data))
165 Вызывает SteamSubsystem->QueueAsyncTask(NewTask)
166 Возвращает true
```

<a id="sym-555830"></a>

## FOnlineEncryptedAppTicketSteam::OnAPICallComplete

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineEncryptedAppTicketInterfaceSteam.cpp, строка 169 · function

```
void FOnlineEncryptedAppTicketSteam::OnAPICallComplete(bool bEncryptedDataAvailable,int32 ResultCode)
```

AST · строки 169–177

```
172 Записывает в TicketState значение bEncryptedDataAvailable ? ESteamEncryptedAppTicketState::TicketAvailable : ESteamEncryptedAppTicketState::TicketFailure
176 Вызывает OnEncryptedAppTicketResultDelegate.Broadcast(bEncryptedDataAvailable, ResultCode)
```

<a id="sym-555831"></a>

## FOnlineEncryptedAppTicketSteam::GetEncryptedAppTicket

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineEncryptedAppTicketInterfaceSteam.cpp, строка 179 · function

```
bool FOnlineEncryptedAppTicketSteam::GetEncryptedAppTicket(TArray<uint8> & OutEncryptedData)
```

AST · строки 179–232

```
181 Если (TicketState == ESteamEncryptedAppTicketState::TicketAvailable)
184   Объявляет — ISteamUser* const SteamUserPtr = SteamUser();
185   Если (SteamUserPtr)
187     Объявляет — uint32 ExactTicketSize = 0;
188     Вызывает SteamUserPtr->GetEncryptedAppTicket(nullptr, 0, &ExactTicketSize)
190     Если (ExactTicketSize > 0)
192       Вызывает OutEncryptedData.Reset()
193       Вызывает OutEncryptedData.Reserve(ExactTicketSize)
194       Вызывает OutEncryptedData.AddUninitialized(ExactTicketSize)
196       Если (SteamUserPtr->GetEncryptedAppTicket(OutEncryptedData.GetData(), OutEncryptedData.GetAllocatedSize(), &ExactTicketSize))
200         Возвращает true
204     Вызывает UE_LOG_ONLINE(Warning, TEXT("Getting encrypted application ticket failed!"))
207 Иначе
209   Выбор ветви — switch (TicketState)
211     Ветка ESteamEncryptedAppTicketState::None
212       Вызывает UE_LOG_ONLINE(Warning, TEXT("Unable to get encrypted application ticket, it hasn't been requested!"))
213       Выходит из ближайшего цикла или switch — break;
215     Ветка ESteamEncryptedAppTicketState::TicketRequested
216       Вызывает UE_LOG_ONLINE(Warning, TEXT("Encrypted ticket is not yet available!"))
217       Выходит из ближайшего цикла или switch — break;
219     Ветка ESteamEncryptedAppTicketState::TicketFailure
220       Вызывает UE_LOG_ONLINE(Warning, TEXT("Failed to get encrypted application ticket due to the original request failing."))
221       Выходит из ближайшего цикла или switch — break;
223     Ветка default
224       Вызывает UE_LOG_ONLINE(Warning, TEXT("Failed to get encrypted application ticket, unknown reason."))
225       Выходит из ближайшего цикла или switch — break;
230 Вызывает OutEncryptedData.Reset()
231 Возвращает false
```

<a id="sym-555832"></a>

## FOnlineEncryptedAppTicketSteam::Exec_Dev

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineEncryptedAppTicketInterfaceSteam.cpp, строка 234 · function

```
bool FOnlineEncryptedAppTicketSteam::Exec_Dev(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 234–289

```
236 Ветка препроцессора — #if !UE_BUILD_SHIPPING
237   Если (FParse::Command(&Cmd, TEXT("RequestEncryptedAppTicket")))
242     Объявляет — FString StringDataToEncrypt = FParse::Token(Cmd, 0);
244     Объявляет — int SizeOfDataToEncrypt = 0;
245     Объявляет — void* DataToEncryptPtr = nullptr;
246     Если (StringDataToEncrypt.GetAllocatedSize() > 0)
248       Записывает в DataToEncryptPtr значение &StringDataToEncrypt[0]
249       Записывает в SizeOfDataToEncrypt значение StringDataToEncrypt.Len()
252     Вызывает Ar.Log(ELogVerbosity::Display, FString::Printf( TEXT("Requesting encrypted application ticket: DataToEncrypt: %p, SizeOfDataToEncrypt: %d."), DataToEncryptPtr, SizeOfDataToEncrypt))
256     Объявляет — const bool bSuccess = RequestEncryptedAppTicket(DataToEncryptPtr, SizeOfDataToEncrypt);
258     Вызывает Ar.Log(ELogVerbosity::Display, FString::Printf(TEXT("Requesting encrypted application ticket %s"), bSuccess ? TEXT("SUCCEEDED.") : TEXT("FAILED!")))
262     Возвращает true
264   Иначе
264     Если (FParse::Command(&Cmd, TEXT("GetEncryptedAppTicket")))
268       Объявляет — TArray<uint8> DataBuffer;
269       Вызывает Ar.Log(ELogVerbosity::Display, TEXT("Trying to get encrypted application ticket."))
271       Объявляет — const bool bSuccess = GetEncryptedAppTicket(DataBuffer);
272       Если (bSuccess)
274         Объявляет — FString RetrievedHexBytes = BytesToHex(DataBuffer.GetData(), DataBuffer.Num());
275         Вызывает Ar.Log(ELogVerbosity::Display, FString::Printf( TEXT("Getting encrypted application ticket SUCCEEDED, encrypted ticket size: %u, data retrieved: %s"), DataBuffer.Num(), *RetrievedHexBytes))
279       Иначе
281         Вызывает Ar.Log(ELogVerbosity::Display, TEXT("Getting encrypted application ticket FAILED!"))
284       Возвращает true
288 Возвращает false
```

<a id="sym-555833"></a>

## FOnlineAsyncEventSteamExternalUITriggered::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineExternalUIInterfaceSteam.cpp, строка 16 · function

```
FString FOnlineAsyncEventSteamExternalUITriggered::ToString() const
```

AST · строки 16–19

```
18 Возвращает FString::Printf(TEXT("FOnlineAsyncEventSteamExternalUITriggered bIsActive: %d"), bIsActive)
```

<a id="sym-555834"></a>

## FOnlineAsyncEventSteamExternalUITriggered::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineExternalUIInterfaceSteam.cpp, строка 21 · function

```
void FOnlineAsyncEventSteamExternalUITriggered::TriggerDelegates()
```

AST · строки 21–49

```
23 Вызывает FOnlineAsyncEvent::TriggerDelegates()
24 Объявляет — IOnlineExternalUIPtr ExternalUIInterface = Subsystem->GetExternalUIInterface();
25 Вызывает ExternalUIInterface->TriggerOnExternalUIChangeDelegates(bIsActive)
28 Если (!bIsActive)
30   Объявляет — FOnlineExternalUISteamPtr ExternalUISteam = StaticCastSharedPtr<FOnlineExternalUISteam>(ExternalUIInterface);
31   Вызывает ExternalUISteam->ProfileUIClosedDelegate.ExecuteIfBound()
32   Вызывает ExternalUISteam->ProfileUIClosedDelegate.Unbind()
35   Вызывает ExternalUISteam->ShowMessageClosedDelegate.ExecuteIfBound(ExternalUISteam->bMessageSent)
36   Вызывает ExternalUISteam->ShowMessageClosedDelegate.Unbind()
37   Записывает в ExternalUISteam->bMessageSent значение false
42   Вызывает ExternalUISteam->ShowStoreClosedDelegate.ExecuteIfBound(true)
43   Вызывает ExternalUISteam->ShowStoreClosedDelegate.Unbind()
46   Вызывает ExternalUISteam->ShowWebUrlClosedDelegate.ExecuteIfBound(TEXT(""))
47   Вызывает ExternalUISteam->ShowWebUrlClosedDelegate.Unbind()
```

<a id="sym-555835"></a>

## FOnlineExternalUISteam::ShowLoginUI

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineExternalUIInterfaceSteam.cpp, строка 51 · function

```
bool FOnlineExternalUISteam::ShowLoginUI(const int ControllerIndex,bool bShowOnlineOnly,bool bShowSkipButton,const FOnLoginUIClosedDelegate & Delegate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–54

```
53 Возвращает false
```

<a id="sym-555836"></a>

## FOnlineExternalUISteam::ShowAccountCreationUI

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineExternalUIInterfaceSteam.cpp, строка 56 · function

```
bool FOnlineExternalUISteam::ShowAccountCreationUI(const int ControllerIndex,const FOnAccountCreationUIClosedDelegate & Delegate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 56–59

```
58 Возвращает false
```

<a id="sym-555837"></a>

## FOnlineExternalUISteam::ShowFriendsUI

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineExternalUIInterfaceSteam.cpp, строка 61 · function

```
bool FOnlineExternalUISteam::ShowFriendsUI(int32 LocalUserNum)
```

AST · строки 61–65

```
63 Вызывает SteamFriends()->ActivateGameOverlay("Friends")
64 Возвращает true
```

<a id="sym-555838"></a>

## FOnlineExternalUISteam::ShowInviteUI

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineExternalUIInterfaceSteam.cpp, строка 67 · function

```
bool FOnlineExternalUISteam::ShowInviteUI(int32 LocalUserNum,FName SessionName)
```

AST · строки 67–94

```
69 Объявляет — IOnlineSessionPtr SessionInt = SteamSubsystem->GetSessionInterface();
70 Если (!SessionInt.IsValid())
72   Возвращает false
75 Объявляет — const FNamedOnlineSession* const Session = SessionInt->GetNamedSession(SessionName);
76 Если (Session && Session->SessionInfo.IsValid())
78   Объявляет — const FOnlineSessionInfoSteam* const SessionInfo = (FOnlineSessionInfoSteam*)(Session->SessionInfo.Get());
79   Если (SessionInfo->SessionType == ESteamSession::LobbySession && SessionInfo->SessionId->IsValid())
82     Вызывает SteamFriends()->ActivateGameOverlayInviteDialog(*SessionInfo->SessionId)
84   Иначе
84     Если (SessionInfo->SessionType == ESteamSession::AdvertisedSessionHost || SessionInfo->SessionType == ESteamSession::AdvertisedSessionClient)
88       Вызывает SteamFriends()->ActivateGameOverlay("LobbyInvite")
90   Возвращает true
93 Возвращает false
```

<a id="sym-555839"></a>

## FOnlineExternalUISteam::ShowAchievementsUI

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineExternalUIInterfaceSteam.cpp, строка 96 · function

```
bool FOnlineExternalUISteam::ShowAchievementsUI(int32 LocalUserNum)
```

AST · строки 96–100

```
98 Вызывает SteamFriends()->ActivateGameOverlay("Achievements")
99 Возвращает true
```

<a id="sym-555840"></a>

## FOnlineExternalUISteam::ShowLeaderboardUI

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineExternalUIInterfaceSteam.cpp, строка 102 · function

```
bool FOnlineExternalUISteam::ShowLeaderboardUI(const FString & LeaderboardName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 102–105

```
104 Возвращает false
```

<a id="sym-555841"></a>

## FOnlineExternalUISteam::ShowWebURL

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineExternalUIInterfaceSteam.cpp, строка 107 · function

```
bool FOnlineExternalUISteam::ShowWebURL(const FString & Url,const FShowWebUrlParams & ShowParams,const FOnShowWebUrlClosedDelegate & Delegate)
```

AST · строки 107–120

```
109 Если (!Url.StartsWith(TEXT("https://")))
111   Вызывает SteamFriends()->ActivateGameOverlayToWebPage(TCHAR_TO_UTF8(*FString::Printf(TEXT("https://%s"), *Url)))
113 Иначе
115   Вызывает SteamFriends()->ActivateGameOverlayToWebPage(TCHAR_TO_UTF8(*Url))
118 Записывает в ShowWebUrlClosedDelegate значение Delegate
119 Возвращает true
```

<a id="sym-555842"></a>

## FOnlineExternalUISteam::CloseWebURL

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineExternalUIInterfaceSteam.cpp, строка 122 · function

```
bool FOnlineExternalUISteam::CloseWebURL()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 122–125

```
124 Возвращает false
```

<a id="sym-555843"></a>

## FOnlineExternalUISteam::ShowProfileUI

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineExternalUIInterfaceSteam.cpp, строка 127 · function

```
bool FOnlineExternalUISteam::ShowProfileUI(const FUniqueNetId & Requestor,const FUniqueNetId & Requestee,const FOnProfileUIClosedDelegate & Delegate)
```

AST · строки 127–133

```
129 Вызывает SteamFriends()->ActivateGameOverlayToUser(TCHAR_TO_UTF8(TEXT("steamid")), (const FUniqueNetIdSteam&)Requestee)
131 Записывает в ProfileUIClosedDelegate значение Delegate
132 Возвращает true
```

<a id="sym-555844"></a>

## FOnlineExternalUISteam::ShowAccountUpgradeUI

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineExternalUIInterfaceSteam.cpp, строка 135 · function

```
bool FOnlineExternalUISteam::ShowAccountUpgradeUI(const FUniqueNetId & UniqueId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 135–138

```
137 Возвращает false
```

<a id="sym-555845"></a>

## FOnlineExternalUISteam::ShowStoreUI

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineExternalUIInterfaceSteam.cpp, строка 140 · function

```
bool FOnlineExternalUISteam::ShowStoreUI(int32 LocalUserNum,const FShowStoreParams & ShowParams,const FOnShowStoreUIClosedDelegate & Delegate)
```

AST · строки 140–158

```
142 Если (!ShowParams.ProductId.IsNumeric() || ShowParams.ProductId.IsEmpty())
144   Возвращает false
147 Объявляет — uint32 ProductId = (uint32)FCString::Atoi(*ShowParams.ProductId);
149 Если (ProductId == 0)
151   Возвращает false
154 Вызывает SteamFriends()->ActivateGameOverlayToStore(ProductId, ShowParams.bAddToCart ? k_EOverlayToStoreFlag_AddToCartAndShow : k_EOverlayToStoreFlag_None)
155 Записывает в ShowStoreClosedDelegate значение Delegate
157 Возвращает true
```

<a id="sym-555846"></a>

## FOnlineExternalUISteam::ShowSendMessageUI

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineExternalUIInterfaceSteam.cpp, строка 160 · function

```
bool FOnlineExternalUISteam::ShowSendMessageUI(int32 LocalUserNum,const FShowSendMessageParams & ShowParams,const FOnShowSendMessageUIClosedDelegate & Delegate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 160–164

```
163 Возвращает false
```

<a id="sym-555847"></a>

## FOnlineExternalUISteam::ShowSendMessageToUserUI

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineExternalUIInterfaceSteam.cpp, строка 166 · function

```
bool FOnlineExternalUISteam::ShowSendMessageToUserUI(int32 LocalUserNum,const FUniqueNetId & Recipient,const FShowSendMessageParams & ShowParams,const FOnShowSendMessageUIClosedDelegate & Delegate)
```

AST · строки 166–181

```
168 Объявляет — const FUniqueNetIdSteam& TargetUser = (const FUniqueNetIdSteam&)Recipient;
169 Объявляет — const FString MessageToSend = ShowParams.DisplayMessage.ToString();
171 Если (!TargetUser.IsValid() || MessageToSend.IsEmpty())
173   Возвращает false
175 Записывает в ShowMessageClosedDelegate значение Delegate
177 Записывает в bMessageSent значение SteamFriends()->ReplyToFriendMessage(TargetUser, TCHAR_TO_UTF8(*MessageToSend))
178 Вызывает SteamFriends()->ActivateGameOverlayToUser(TCHAR_TO_UTF8(TEXT("chat")), TargetUser)
180 Возвращает true
```

<a id="sym-555848"></a>

## FOnlineAsyncEventSteamExternalUITriggered::FOnlineAsyncEventSteamExternalUITriggered

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineExternalUIInterfaceSteam.h, строка 20 · function

```
FOnlineAsyncEventSteamExternalUITriggered::FOnlineAsyncEventSteamExternalUITriggered()
```

AST · строки 20–24

```
20 Инициализирует — : FOnlineAsyncEvent(NULL), bIsActive(false)
23 Пустое тело функции.
```

<a id="sym-555849"></a>

## FOnlineAsyncEventSteamExternalUITriggered::FOnlineAsyncEventSteamExternalUITriggered

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineExternalUIInterfaceSteam.h, строка 28 · function

```
FOnlineAsyncEventSteamExternalUITriggered::FOnlineAsyncEventSteamExternalUITriggered(FOnlineSubsystemSteam * InSteamSubsystem,bool bInIsActive)
```

AST · строки 28–32

```
28 Инициализирует — : FOnlineAsyncEvent(InSteamSubsystem), bIsActive(bInIsActive)
31 Пустое тело функции.
```

<a id="sym-555850"></a>

## FOnlineAsyncEventSteamExternalUITriggered::~FOnlineAsyncEventSteamExternalUITriggered

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineExternalUIInterfaceSteam.h, строка 34 · function

```
FOnlineAsyncEventSteamExternalUITriggered::~FOnlineAsyncEventSteamExternalUITriggered()
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-555851"></a>

## FOnlineAsyncEventSteamExternalUITriggered::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineExternalUIInterfaceSteam.h, строка 41 · prototype

```
FString FOnlineAsyncEventSteamExternalUITriggered::ToString() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555833)

Комментарий исходника

```
Get a human readable description of task
```

<a id="sym-555852"></a>

## FOnlineAsyncEventSteamExternalUITriggered::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineExternalUIInterfaceSteam.h, строка 46 · prototype

```
void FOnlineAsyncEventSteamExternalUITriggered::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0556.md#sym-555834)

Комментарий исходника

```
Async task is given a chance to trigger it's delegates
```

<a id="sym-555853"></a>

## FOnlineExternalUISteam::FOnlineExternalUISteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineExternalUIInterfaceSteam.h, строка 60 · prototype

```
FOnlineExternalUISteam::FOnlineExternalUISteam()
```

Явное объявление · строки 60–60

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-555854"></a>

## FOnlineExternalUISteam::~FOnlineExternalUISteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineExternalUIInterfaceSteam.h, строка 81 · function

```
FOnlineExternalUISteam::~FOnlineExternalUISteam()
```

AST · строки 81–83

```
82 Пустое тело функции.
```

<a id="sym-555855"></a>

## FOnlineExternalUISteam::ShowLoginUI

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineExternalUIInterfaceSteam.h, строка 86 · prototype

```
bool FOnlineExternalUISteam::ShowLoginUI(const int ControllerIndex,bool bShowOnlineOnly,bool bShowSkipButton,const FOnLoginUIClosedDelegate & Delegate=FOnLoginUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0556.md#sym-555835)

Комментарий исходника

```
IOnlineExternalUI
```

<a id="sym-555856"></a>

## FOnlineExternalUISteam::ShowAccountCreationUI

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineExternalUIInterfaceSteam.h, строка 87 · prototype

```
bool FOnlineExternalUISteam::ShowAccountCreationUI(const int ControllerIndex,const FOnAccountCreationUIClosedDelegate & Delegate=FOnAccountCreationUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0556.md#sym-555836)

<a id="sym-555857"></a>

## FOnlineExternalUISteam::ShowFriendsUI

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineExternalUIInterfaceSteam.h, строка 88 · prototype

```
bool FOnlineExternalUISteam::ShowFriendsUI(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0556.md#sym-555837)

<a id="sym-555858"></a>

## FOnlineExternalUISteam::ShowInviteUI

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineExternalUIInterfaceSteam.h, строка 89 · prototype

```
bool FOnlineExternalUISteam::ShowInviteUI(int32 LocalUserNum,FName SessionName=NAME_GameSession)
```

[Разбор связанной реализации](symbols-0556.md#sym-555838)

<a id="sym-555859"></a>

## FOnlineExternalUISteam::ShowAchievementsUI

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineExternalUIInterfaceSteam.h, строка 90 · prototype

```
bool FOnlineExternalUISteam::ShowAchievementsUI(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0556.md#sym-555839)

<a id="sym-555860"></a>

## FOnlineExternalUISteam::ShowLeaderboardUI

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineExternalUIInterfaceSteam.h, строка 91 · prototype

```
bool FOnlineExternalUISteam::ShowLeaderboardUI(const FString & LeaderboardName)
```

[Разбор связанной реализации](symbols-0556.md#sym-555840)

<a id="sym-555861"></a>

## FOnlineExternalUISteam::ShowWebURL

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineExternalUIInterfaceSteam.h, строка 92 · prototype

```
bool FOnlineExternalUISteam::ShowWebURL(const FString & Url,const FShowWebUrlParams & ShowParams,const FOnShowWebUrlClosedDelegate & Delegate=FOnShowWebUrlClosedDelegate ())
```

[Разбор связанной реализации](symbols-0556.md#sym-555841)

<a id="sym-555862"></a>

## FOnlineExternalUISteam::CloseWebURL

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineExternalUIInterfaceSteam.h, строка 93 · prototype

```
bool FOnlineExternalUISteam::CloseWebURL()
```

[Разбор связанной реализации](symbols-0556.md#sym-555842)

<a id="sym-555863"></a>

## FOnlineExternalUISteam::ShowProfileUI

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineExternalUIInterfaceSteam.h, строка 94 · prototype

```
bool FOnlineExternalUISteam::ShowProfileUI(const FUniqueNetId & Requestor,const FUniqueNetId & Requestee,const FOnProfileUIClosedDelegate & Delegate=FOnProfileUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0556.md#sym-555843)

<a id="sym-555864"></a>

## FOnlineExternalUISteam::ShowAccountUpgradeUI

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineExternalUIInterfaceSteam.h, строка 95 · prototype

```
bool FOnlineExternalUISteam::ShowAccountUpgradeUI(const FUniqueNetId & UniqueId)
```

[Разбор связанной реализации](symbols-0556.md#sym-555844)

<a id="sym-555865"></a>

## FOnlineExternalUISteam::ShowStoreUI

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineExternalUIInterfaceSteam.h, строка 96 · prototype

```
bool FOnlineExternalUISteam::ShowStoreUI(int32 LocalUserNum,const FShowStoreParams & ShowParams,const FOnShowStoreUIClosedDelegate & Delegate=FOnShowStoreUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0556.md#sym-555845)

<a id="sym-555866"></a>

## FOnlineExternalUISteam::ShowSendMessageUI

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineExternalUIInterfaceSteam.h, строка 97 · prototype

```
bool FOnlineExternalUISteam::ShowSendMessageUI(int32 LocalUserNum,const FShowSendMessageParams & ShowParams,const FOnShowSendMessageUIClosedDelegate & Delegate=FOnShowSendMessageUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0556.md#sym-555846)

<a id="sym-555867"></a>

## FOnlineExternalUISteam::ShowSendMessageToUserUI

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineExternalUIInterfaceSteam.h, строка 98 · prototype

```
bool FOnlineExternalUISteam::ShowSendMessageToUserUI(int32 LocalUserNum,const FUniqueNetId & Recipient,const FShowSendMessageParams & ShowParams,const FOnShowSendMessageUIClosedDelegate & Delegate=FOnShowSendMessageUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0556.md#sym-555847)

<a id="sym-555868"></a>

## FOnlineFriendSteam::FOnlineFriendSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.cpp, строка 13 · function

```
FOnlineFriendSteam::FOnlineFriendSteam(const CSteamID & InUserId)
```

AST · строки 13–16

```
14 Инициализирует — : UserId(FUniqueNetIdSteam::Create(InUserId))
15 Пустое тело функции.
```

<a id="sym-555869"></a>

## FOnlineFriendSteam::GetUserId

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.cpp, строка 18 · function

```
FUniqueNetIdRef FOnlineFriendSteam::GetUserId() const
```

AST · строки 18–21

```
20 Возвращает UserId
```

<a id="sym-555870"></a>

## FOnlineFriendSteam::GetRealName

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.cpp, строка 23 · function

```
FString FOnlineFriendSteam::GetRealName() const
```

AST · строки 23–28

```
25 Объявляет — FString Result;
26 Вызывает GetAccountData(TEXT("nickname"),Result)
27 Возвращает Result
```

<a id="sym-555871"></a>

## FOnlineFriendSteam::GetDisplayName

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.cpp, строка 30 · function

```
FString FOnlineFriendSteam::GetDisplayName(const FString & Platform) const
```

AST · строки 30–35

```
32 Объявляет — FString Result;
33 Вызывает GetAccountData(TEXT("nickname"),Result)
34 Возвращает Result
```

<a id="sym-555872"></a>

## FOnlineFriendSteam::GetUserAttribute

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.cpp, строка 37 · function

```
bool FOnlineFriendSteam::GetUserAttribute(const FString & AttrName,FString & OutAttrValue) const
```

Возвращает результат GetAccountData с аргументами AttrName,OutAttrValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает GetAccountData(AttrName,OutAttrValue)
```

<a id="sym-555873"></a>

## FOnlineFriendSteam::GetInviteStatus

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.cpp, строка 42 · function

```
EInviteStatus::Type FOnlineFriendSteam::GetInviteStatus() const
```

AST · строки 42–45

```
44 Возвращает EInviteStatus::Accepted
```

<a id="sym-555874"></a>

## FOnlineFriendSteam::GetPresence

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.cpp, строка 47 · function

```
const FOnlineUserPresence & FOnlineFriendSteam::GetPresence() const
```

Границы Ctags · строки 47–77

```
50 Если (IOnlineSubsystem* SteamOSS = IOnlineSubsystem::Get(STEAM_SUBSYSTEM))
53   Если (FOnlinePresenceSteam* OnlinePresence = static_cast<FOnlinePresenceSteam*>(SteamOSS->GetPresenceInterface().Get()))
56     Объявляет — TSharedPtr<FOnlineUserPresence> Presence;
57     Объявляет — EOnlineCachedResult::Type Result = OnlinePresence->GetCachedPresence(*UserId, Presence);
60     Если (Result == EOnlineCachedResult::Type::NotFound)
63       Вызывает OnlinePresence->UpdatePresenceForUser(*UserId)
66       Вызывает OnlinePresence->GetCachedPresence(*UserId, Presence)
69     Если (Presence.IsValid())
71       Возвращает *Presence
76 Возвращает EmptyPresence
```

<a id="sym-555875"></a>

## FOnlineFriendsSteam::FOnlineFriendsSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.cpp, строка 81 · function

```
FOnlineFriendsSteam::FOnlineFriendsSteam(FOnlineSubsystemSteam * InSteamSubsystem)
```

AST · строки 81–89

```
81 Инициализирует — : SteamSubsystem(InSteamSubsystem), SteamUserPtr(NULL), SteamFriendsPtr(NULL)
86 Вызывает check(SteamSubsystem)
87 Записывает в SteamUserPtr значение SteamUser()
88 Записывает в SteamFriendsPtr значение SteamFriends()
```

<a id="sym-555876"></a>

## FOnlineFriendsSteam::ReadFriendsList

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.cpp, строка 91 · function

```
bool FOnlineFriendsSteam::ReadFriendsList(int32 LocalUserNum,const FString & ListName,const FOnReadFriendsListComplete & Delegate)
```

AST · строки 91–111

```
93 Объявляет — FString ErrorStr;
94 Если (LocalUserNum < MAX_LOCAL_PLAYERS && SteamUserPtr != NULL && SteamUserPtr->BLoggedOn() && SteamFriendsPtr != NULL)
99   Вызывает SteamSubsystem->QueueAsyncTask(new FOnlineAsyncTaskSteamReadFriendsList(this, LocalUserNum, ListName, Delegate))
101 Иначе
103   Записывает в ErrorStr значение FString::Printf(TEXT("No valid LocalUserNum=%d"), LocalUserNum)
105 Если (!ErrorStr.IsEmpty())
107   Вызывает Delegate.ExecuteIfBound(LocalUserNum, false, ListName, ErrorStr)
108   Возвращает false
110 Возвращает true
```

<a id="sym-555877"></a>

## FOnlineFriendsSteam::DeleteFriendsList

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.cpp, строка 113 · function

```
bool FOnlineFriendsSteam::DeleteFriendsList(int32 LocalUserNum,const FString & ListName,const FOnDeleteFriendsListComplete & Delegate)
```

AST · строки 113–117

```
115 Вызывает Delegate.ExecuteIfBound(LocalUserNum, false, ListName, FString(TEXT("DeleteFriendsList() is not supported")))
116 Возвращает false
```

<a id="sym-555878"></a>

## FOnlineFriendsSteam::SendInvite

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.cpp, строка 119 · function

```
bool FOnlineFriendsSteam::SendInvite(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnSendInviteComplete & Delegate)
```

AST · строки 119–123

```
121 Вызывает Delegate.ExecuteIfBound(LocalUserNum, false, FriendId, ListName, FString(TEXT("SendInvite() is not supported")))
122 Возвращает false
```

<a id="sym-555879"></a>

## FOnlineFriendsSteam::AcceptInvite

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.cpp, строка 125 · function

```
bool FOnlineFriendsSteam::AcceptInvite(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnAcceptInviteComplete & Delegate)
```

AST · строки 125–129

```
127 Вызывает Delegate.ExecuteIfBound(LocalUserNum, false, FriendId, ListName, FString(TEXT("AcceptInvite() is not supported")))
128 Возвращает false
```

<a id="sym-555880"></a>

## FOnlineFriendsSteam::RejectInvite

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.cpp, строка 131 · function

```
bool FOnlineFriendsSteam::RejectInvite(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

AST · строки 131–135

```
133 Вызывает TriggerOnRejectInviteCompleteDelegates(LocalUserNum, false, FriendId, ListName, FString(TEXT("RejectInvite() is not supported")))
134 Возвращает false
```

<a id="sym-555881"></a>

## FOnlineFriendsSteam::SetFriendAlias

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.cpp, строка 137 · function

```
void FOnlineFriendsSteam::SetFriendAlias(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FString & Alias,const FOnSetFriendAliasComplete & Delegate)
```

AST · строки 137–145

```
139 Объявляет — FUniqueNetIdRef FriendIdRef = FriendId.AsShared();
140 Вызывает SteamSubsystem->ExecuteNextTick([LocalUserNum, FriendIdRef, ListName, Delegate]() { UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsSteam::SetFriendAlias is not supported")); Delegate.ExecuteIfBound(LocalUserNum, *FriendIdRef, ListName, FOnlineError(EOnlineErrorResult::NotImplemented)); })
```

<a id="sym-555882"></a>

## FOnlineFriendsSteam::SetFriendAlias::__anon43e4915d0102

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.cpp, строка 141 · function

```
FOnlineFriendsSteam::SetFriendAlias::__anon43e4915d0102()
```

Лямбда AST · строки 141–144

```
140 Захват лямбды — [LocalUserNum, FriendIdRef, ListName, Delegate]
142 Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsSteam::SetFriendAlias is not supported"))
143 Вызывает Delegate.ExecuteIfBound(LocalUserNum, *FriendIdRef, ListName, FOnlineError(EOnlineErrorResult::NotImplemented))
```

<a id="sym-555883"></a>

## FOnlineFriendsSteam::DeleteFriendAlias

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.cpp, строка 147 · function

```
void FOnlineFriendsSteam::DeleteFriendAlias(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnDeleteFriendAliasComplete & Delegate)
```

AST · строки 147–155

```
149 Объявляет — FUniqueNetIdRef FriendIdRef = FriendId.AsShared();
150 Вызывает SteamSubsystem->ExecuteNextTick([LocalUserNum, FriendIdRef, ListName, Delegate]() { UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsSteam::DeleteFriendAlias is not supported")); Delegate.ExecuteIfBound(LocalUserNum, *FriendIdRef, ListName, FOnlineError(EOnlineErrorResult::NotImplemented)); })
```

<a id="sym-555884"></a>

## FOnlineFriendsSteam::DeleteFriendAlias::__anon43e4915d0202

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.cpp, строка 151 · function

```
FOnlineFriendsSteam::DeleteFriendAlias::__anon43e4915d0202()
```

Лямбда AST · строки 151–154

```
150 Захват лямбды — [LocalUserNum, FriendIdRef, ListName, Delegate]
152 Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsSteam::DeleteFriendAlias is not supported"))
153 Вызывает Delegate.ExecuteIfBound(LocalUserNum, *FriendIdRef, ListName, FOnlineError(EOnlineErrorResult::NotImplemented))
```

<a id="sym-555885"></a>

## FOnlineFriendsSteam::DeleteFriend

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.cpp, строка 157 · function

```
bool FOnlineFriendsSteam::DeleteFriend(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

AST · строки 157–161

```
159 Вызывает TriggerOnDeleteFriendCompleteDelegates(LocalUserNum, false, FriendId, ListName, FString(TEXT("DeleteFriend() is not supported")))
160 Возвращает false
```

<a id="sym-555886"></a>

## FOnlineFriendsSteam::GetFriendsList

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.cpp, строка 163 · function

```
bool FOnlineFriendsSteam::GetFriendsList(int32 LocalUserNum,const FString & ListName,TArray<TSharedRef<FOnlineFriend>> & OutFriends)
```

AST · строки 163–182

```
165 Объявляет — bool bResult = false;
166 Если (LocalUserNum < MAX_LOCAL_PLAYERS && SteamUserPtr != NULL && SteamUserPtr->BLoggedOn() && SteamFriendsPtr != NULL)
171   Объявляет — FSteamFriendsList* FriendsList = FriendsLists.Find(LocalUserNum);
172   Если (FriendsList != NULL)
174     Цикл — for (int32 FriendIdx=0; FriendIdx < FriendsList->Friends.Num(); FriendIdx++)
176       Вызывает OutFriends.Add(FriendsList->Friends[FriendIdx])
178     Записывает в bResult значение true
181 Возвращает bResult
```

<a id="sym-555887"></a>

## FOnlineFriendsSteam::GetFriend

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.cpp, строка 184 · function

```
TSharedPtr<FOnlineFriend> FOnlineFriendsSteam::GetFriend(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

AST · строки 184–206

```
186 Объявляет — TSharedPtr<FOnlineFriend> Result;
187 Если (LocalUserNum < MAX_LOCAL_PLAYERS && SteamUserPtr != NULL && SteamUserPtr->BLoggedOn() && SteamFriendsPtr != NULL)
192   Объявляет — FSteamFriendsList* FriendsList = FriendsLists.Find(LocalUserNum);
193   Если (FriendsList != NULL)
195     Цикл — for (int32 FriendIdx=0; FriendIdx < FriendsList->Friends.Num(); FriendIdx++)
197       Если (*FriendsList->Friends[FriendIdx]->GetUserId() == FriendId)
199         Записывает в Result значение FriendsList->Friends[FriendIdx]
200         Выходит из ближайшего цикла или switch — break;
205 Возвращает Result
```

<a id="sym-555888"></a>

## FOnlineFriendsSteam::IsFriend

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.cpp, строка 208 · function

```
bool FOnlineFriendsSteam::IsFriend(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

AST · строки 208–221

```
210 Объявляет — bool bIsFriend = false;
211 Если (LocalUserNum < MAX_LOCAL_PLAYERS && SteamUserPtr != NULL && SteamUserPtr->BLoggedOn() && SteamFriendsPtr != NULL)
217   Объявляет — const CSteamID SteamPlayerId(*(uint64*)FriendId.GetBytes());
218   Записывает в bIsFriend значение SteamFriendsPtr->GetFriendRelationship(SteamPlayerId) == k_EFriendRelationshipFriend
220 Возвращает bIsFriend
```

<a id="sym-555889"></a>

## FOnlineFriendsSteam::QueryRecentPlayers

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.cpp, строка 223 · function

```
bool FOnlineFriendsSteam::QueryRecentPlayers(const FUniqueNetId & UserId,const FString & Namespace)
```

AST · строки 223–230

```
225 Вызывает UE_LOG_ONLINE_FRIEND(Verbose, TEXT("FOnlineFriendsSteam::QueryRecentPlayers()"))
227 Вызывает TriggerOnQueryRecentPlayersCompleteDelegates(UserId, Namespace, false, TEXT("not implemented"))
229 Возвращает false
```

<a id="sym-555890"></a>

## FOnlineFriendsSteam::GetRecentPlayers

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.cpp, строка 232 · function

```
bool FOnlineFriendsSteam::GetRecentPlayers(const FUniqueNetId & UserId,const FString & Namespace,TArray<TSharedRef<FOnlineRecentPlayer>> & OutRecentPlayers)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 232–235

```
234 Возвращает false
```

<a id="sym-555891"></a>

## FOnlineFriendsSteam::DumpRecentPlayers

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.cpp, строка 237 · function

```
void FOnlineFriendsSteam::DumpRecentPlayers() const
```

AST · строки 237–239

```
238 Пустое тело функции.
```

<a id="sym-555892"></a>

## FOnlineFriendsSteam::BlockPlayer

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.cpp, строка 241 · function

```
bool FOnlineFriendsSteam::BlockPlayer(int32 LocalUserNum,const FUniqueNetId & PlayerId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 241–244

```
243 Возвращает false
```

<a id="sym-555893"></a>

## FOnlineFriendsSteam::UnblockPlayer

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.cpp, строка 246 · function

```
bool FOnlineFriendsSteam::UnblockPlayer(int32 LocalUserNum,const FUniqueNetId & PlayerId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 246–249

```
248 Возвращает false
```

<a id="sym-555894"></a>

## FOnlineFriendsSteam::QueryBlockedPlayers

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.cpp, строка 251 · function

```
bool FOnlineFriendsSteam::QueryBlockedPlayers(const FUniqueNetId & UserId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 251–254

```
253 Возвращает false
```

<a id="sym-555895"></a>

## FOnlineFriendsSteam::GetBlockedPlayers

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.cpp, строка 256 · function

```
bool FOnlineFriendsSteam::GetBlockedPlayers(const FUniqueNetId & UserId,TArray<TSharedRef<FOnlineBlockedPlayer>> & OutBlockedPlayers)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 256–259

```
258 Возвращает false
```

<a id="sym-555896"></a>

## FOnlineFriendsSteam::DumpBlockedPlayers

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.cpp, строка 261 · function

```
void FOnlineFriendsSteam::DumpBlockedPlayers() const
```

AST · строки 261–263

```
262 Пустое тело функции.
```

<a id="sym-555897"></a>

## FOnlineAsyncTaskSteamReadFriendsList::CanAddUserToList

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.cpp, строка 265 · function

```
bool FOnlineAsyncTaskSteamReadFriendsList::CanAddUserToList(bool bIsOnline,bool bIsPlayingThisGame,bool bIsPlayingGameInSession)
```

AST · строки 265–279

```
267 Выбор ветви — switch (FriendsListFilter)
269   Ветка default
270   Ветка EFriendsLists::Default
271     Возвращает true
272   Ветка EFriendsLists::OnlinePlayers
273     Возвращает bIsOnline
274   Ветка EFriendsLists::InGamePlayers
275     Возвращает bIsOnline && bIsPlayingThisGame
276   Ветка EFriendsLists::InGameAndSessionPlayers
277     Возвращает bIsOnline && bIsPlayingThisGame && bIsPlayingGameInSession
```

<a id="sym-555898"></a>

## FOnlineAsyncTaskSteamReadFriendsList::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.cpp, строка 281 · function

```
void FOnlineAsyncTaskSteamReadFriendsList::Finalize()
```

AST · строки 281–330

```
283 Объявляет — FOnlineSubsystemSteam* SteamSubsystem = FriendsPtr->SteamSubsystem;
284 Объявляет — ISteamFriends* SteamFriendsPtr = FriendsPtr->SteamFriendsPtr;
285 Объявляет — FOnlineFriendsSteam::FSteamFriendsList& FriendsList = FriendsPtr->FriendsLists.FindOrAdd(LocalUserNum);
287 Объявляет — const int32 NumFriends = SteamFriendsPtr->GetFriendCount(k_EFriendFlagImmediate);
289 Вызывает FriendsList.Friends.Empty(NumFriends)
291 Цикл — for (int32 Index = 0; Index < NumFriends; Index++)
293   Объявляет — const CSteamID SteamPlayerId = SteamFriendsPtr->GetFriendByIndex(Index, k_EFriendFlagImmediate);
294   Объявляет — const FString NickName(UTF8_TO_TCHAR(SteamFriendsPtr->GetFriendPersonaName(SteamPlayerId)));
297   Объявляет — bool bInASession;
298   Объявляет — FriendGameInfo_t FriendGameInfo;
299   Объявляет — bool bIsPlayingAGame = SteamFriendsPtr->GetFriendGamePlayed(SteamPlayerId, &FriendGameInfo);
300   Объявляет — bool bIsOnline = (SteamFriendsPtr->GetFriendPersonaState(SteamPlayerId) >= k_EPersonaStateOnline);
301   Объявляет — bool bIsPlayingThisGame = (FriendGameInfo.m_gameID.AppID() == SteamSubsystem->GetSteamAppId());
302   Объявляет — bool bHasConnectInformation = (SteamFriendsPtr->GetFriendRichPresence(SteamPlayerId, "connect") != nullptr);
303   Объявляет — FString JoinablePresenceString = UTF8_TO_TCHAR(SteamFriendsPtr->GetFriendRichPresence(SteamPlayerId, "Joinable"));
307   Если (!JoinablePresenceString.IsEmpty())
309     Записывает в bInASession значение (JoinablePresenceString == TEXT("true"))
311   Иначе
313     Записывает в bInASession значение bIsPlayingThisGame && bHasConnectInformation
317   Если (NickName.Len() > 0 && CanAddUserToList(bIsOnline, bIsPlayingThisGame, bInASession))
320     Объявляет — TSharedRef<FOnlineFriendSteam> Friend(new FOnlineFriendSteam(SteamPlayerId));
321     Вызывает FriendsList.Friends.Add(Friend)
324     Вызывает Friend->AccountData.Add(TEXT("nickname"), NickName)
327     Вызывает Friend->GetPresence()
```

<a id="sym-555899"></a>

## FOnlineAsyncTaskSteamReadFriendsList::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.cpp, строка 332 · function

```
void FOnlineAsyncTaskSteamReadFriendsList::TriggerDelegates(void)
```

AST · строки 332–337

```
334 Вызывает FOnlineAsyncTask::TriggerDelegates()
336 Вызывает Delegate.ExecuteIfBound(LocalUserNum, true, EFriendsLists::ToString(FriendsListFilter), FString())
```

<a id="sym-555900"></a>

## FOnlineFriendSteam::GetUserId

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.h, строка 22 · prototype

```
FUniqueNetIdRef FOnlineFriendSteam::GetUserId() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555869)

<a id="sym-555901"></a>

## FOnlineFriendSteam::GetRealName

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.h, строка 23 · prototype

```
FString FOnlineFriendSteam::GetRealName() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555870)

<a id="sym-555902"></a>

## FOnlineFriendSteam::GetDisplayName

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.h, строка 24 · prototype

```
FString FOnlineFriendSteam::GetDisplayName(const FString & Platform=FString ()) const
```

[Разбор связанной реализации](symbols-0556.md#sym-555871)

<a id="sym-555903"></a>

## FOnlineFriendSteam::GetUserAttribute

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.h, строка 25 · prototype

```
bool FOnlineFriendSteam::GetUserAttribute(const FString & AttrName,FString & OutAttrValue) const
```

[Разбор связанной реализации](symbols-0556.md#sym-555872)

<a id="sym-555904"></a>

## FOnlineFriendSteam::GetInviteStatus

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.h, строка 29 · prototype

```
EInviteStatus::Type FOnlineFriendSteam::GetInviteStatus() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555873)

<a id="sym-555905"></a>

## FOnlineFriendSteam::GetPresence

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.h, строка 30 · prototype

```
const FOnlineUserPresence & FOnlineFriendSteam::GetPresence() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555874)

<a id="sym-555906"></a>

## FOnlineFriendSteam::FOnlineFriendSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.h, строка 37 · prototype

```
FOnlineFriendSteam::FOnlineFriendSteam(const CSteamID & InUserId=CSteamID ())
```

[Разбор связанной реализации](symbols-0556.md#sym-555868)

Комментарий исходника

```
Init/default constructor
```

<a id="sym-555907"></a>

## FOnlineFriendSteam::~FOnlineFriendSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.h, строка 40 · function

```
FOnlineFriendSteam::~FOnlineFriendSteam()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-555908"></a>

## FOnlineFriendSteam::GetAccountData

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.h, строка 50 · function

```
bool FOnlineFriendSteam::GetAccountData(const FString & Key,FString & OutVal) const
```

AST · строки 50–59

```
52 Объявляет — const FString* FoundVal = AccountData.Find(Key);
53 Если (FoundVal != NULL)
55   Записывает в OutVal значение *FoundVal
56   Возвращает true
58 Возвращает false
```

<a id="sym-555909"></a>

## FOnlineFriendsSteam::FOnlineFriendsSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.h, строка 103 · prototype

```
FOnlineFriendsSteam::FOnlineFriendsSteam(FOnlineSubsystemSteam * InSteamSubsystem)
```

[Разбор связанной реализации](symbols-0556.md#sym-555875)

Комментарий исходника

```
Initializes the various interfaces

@param InSteamSubsystem the subsystem that owns this object
```

<a id="sym-555910"></a>

## FOnlineFriendsSteam::~FOnlineFriendsSteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.h, строка 105 · function

```
FOnlineFriendsSteam::~FOnlineFriendsSteam()
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-555911"></a>

## FOnlineFriendsSteam::ReadFriendsList

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.h, строка 109 · prototype

```
bool FOnlineFriendsSteam::ReadFriendsList(int32 LocalUserNum,const FString & ListName,const FOnReadFriendsListComplete & Delegate=FOnReadFriendsListComplete ())
```

[Разбор связанной реализации](symbols-0556.md#sym-555876)

<a id="sym-555912"></a>

## FOnlineFriendsSteam::DeleteFriendsList

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.h, строка 110 · prototype

```
bool FOnlineFriendsSteam::DeleteFriendsList(int32 LocalUserNum,const FString & ListName,const FOnDeleteFriendsListComplete & Delegate=FOnDeleteFriendsListComplete ())
```

[Разбор связанной реализации](symbols-0556.md#sym-555877)

<a id="sym-555913"></a>

## FOnlineFriendsSteam::SendInvite

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.h, строка 111 · prototype

```
bool FOnlineFriendsSteam::SendInvite(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnSendInviteComplete & Delegate=FOnSendInviteComplete ())
```

[Разбор связанной реализации](symbols-0556.md#sym-555878)

<a id="sym-555914"></a>

## FOnlineFriendsSteam::AcceptInvite

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.h, строка 112 · prototype

```
bool FOnlineFriendsSteam::AcceptInvite(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnAcceptInviteComplete & Delegate=FOnAcceptInviteComplete ())
```

[Разбор связанной реализации](symbols-0556.md#sym-555879)

<a id="sym-555915"></a>

## FOnlineFriendsSteam::RejectInvite

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.h, строка 113 · prototype

```
bool FOnlineFriendsSteam::RejectInvite(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

[Разбор связанной реализации](symbols-0556.md#sym-555880)

<a id="sym-555916"></a>

## FOnlineFriendsSteam::SetFriendAlias

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.h, строка 114 · prototype

```
void FOnlineFriendsSteam::SetFriendAlias(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FString & Alias,const FOnSetFriendAliasComplete & Delegate=FOnSetFriendAliasComplete ())
```

[Разбор связанной реализации](symbols-0556.md#sym-555881)

<a id="sym-555917"></a>

## FOnlineFriendsSteam::DeleteFriendAlias

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.h, строка 115 · prototype

```
void FOnlineFriendsSteam::DeleteFriendAlias(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnDeleteFriendAliasComplete & Delegate=FOnDeleteFriendAliasComplete ())
```

[Разбор связанной реализации](symbols-0556.md#sym-555883)

<a id="sym-555918"></a>

## FOnlineFriendsSteam::DeleteFriend

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.h, строка 116 · prototype

```
bool FOnlineFriendsSteam::DeleteFriend(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

[Разбор связанной реализации](symbols-0556.md#sym-555885)

<a id="sym-555919"></a>

## FOnlineFriendsSteam::GetFriendsList

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.h, строка 117 · prototype

```
bool FOnlineFriendsSteam::GetFriendsList(int32 LocalUserNum,const FString & ListName,TArray<TSharedRef<FOnlineFriend>> & OutFriends)
```

[Разбор связанной реализации](symbols-0556.md#sym-555886)

<a id="sym-555920"></a>

## FOnlineFriendsSteam::GetFriend

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.h, строка 118 · prototype

```
TSharedPtr<FOnlineFriend> FOnlineFriendsSteam::GetFriend(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

[Разбор связанной реализации](symbols-0556.md#sym-555887)

<a id="sym-555921"></a>

## FOnlineFriendsSteam::IsFriend

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.h, строка 119 · prototype

```
bool FOnlineFriendsSteam::IsFriend(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

[Разбор связанной реализации](symbols-0556.md#sym-555888)

<a id="sym-555922"></a>

## FOnlineFriendsSteam::QueryRecentPlayers

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.h, строка 120 · prototype

```
bool FOnlineFriendsSteam::QueryRecentPlayers(const FUniqueNetId & UserId,const FString & Namespace)
```

[Разбор связанной реализации](symbols-0556.md#sym-555889)

<a id="sym-555923"></a>

## FOnlineFriendsSteam::GetRecentPlayers

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.h, строка 121 · prototype

```
bool FOnlineFriendsSteam::GetRecentPlayers(const FUniqueNetId & UserId,const FString & Namespace,TArray<TSharedRef<FOnlineRecentPlayer>> & OutRecentPlayers)
```

[Разбор связанной реализации](symbols-0556.md#sym-555890)

<a id="sym-555924"></a>

## FOnlineFriendsSteam::DumpRecentPlayers

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.h, строка 122 · prototype

```
void FOnlineFriendsSteam::DumpRecentPlayers() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555891)

<a id="sym-555925"></a>

## FOnlineFriendsSteam::BlockPlayer

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.h, строка 123 · prototype

```
bool FOnlineFriendsSteam::BlockPlayer(int32 LocalUserNum,const FUniqueNetId & PlayerId)
```

[Разбор связанной реализации](symbols-0556.md#sym-555892)

<a id="sym-555926"></a>

## FOnlineFriendsSteam::UnblockPlayer

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.h, строка 124 · prototype

```
bool FOnlineFriendsSteam::UnblockPlayer(int32 LocalUserNum,const FUniqueNetId & PlayerId)
```

[Разбор связанной реализации](symbols-0556.md#sym-555893)

<a id="sym-555927"></a>

## FOnlineFriendsSteam::QueryBlockedPlayers

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.h, строка 125 · prototype

```
bool FOnlineFriendsSteam::QueryBlockedPlayers(const FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0556.md#sym-555894)

<a id="sym-555928"></a>

## FOnlineFriendsSteam::GetBlockedPlayers

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.h, строка 126 · prototype

```
bool FOnlineFriendsSteam::GetBlockedPlayers(const FUniqueNetId & UserId,TArray<TSharedRef<FOnlineBlockedPlayer>> & OutBlockedPlayers)
```

[Разбор связанной реализации](symbols-0556.md#sym-555895)

<a id="sym-555929"></a>

## FOnlineFriendsSteam::DumpBlockedPlayers

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.h, строка 127 · prototype

```
void FOnlineFriendsSteam::DumpBlockedPlayers() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555896)

<a id="sym-555930"></a>

## FOnlineAsyncTaskSteamReadFriendsList::CanAddUserToList

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.h, строка 147 · prototype

```
bool FOnlineAsyncTaskSteamReadFriendsList::CanAddUserToList(bool bIsOnline,bool bIsPlayingThisGame,bool bIsPlayingGameInSession)
```

[Разбор связанной реализации](symbols-0556.md#sym-555897)

<a id="sym-555931"></a>

## FOnlineAsyncTaskSteamReadFriendsList::FOnlineAsyncTaskSteamReadFriendsList

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.h, строка 157 · function

```
FOnlineAsyncTaskSteamReadFriendsList::FOnlineAsyncTaskSteamReadFriendsList(FOnlineFriendsSteam * InFriendsPtr,int32 InLocalUserNum,const FString & InFriendsListFilter,const FOnReadFriendsListComplete & InDelegate)
```

AST · строки 157–180

```
157 Инициализирует — : FriendsPtr(InFriendsPtr), LocalUserNum(InLocalUserNum), Delegate(InDelegate)
162 Вызывает check(FriendsPtr)
164 Если (InFriendsListFilter.Equals(EFriendsLists::ToString(EFriendsLists::OnlinePlayers), ESearchCase::IgnoreCase))
166   Записывает в FriendsListFilter значение EFriendsLists::OnlinePlayers
168 Иначе
168   Если (InFriendsListFilter.Equals(EFriendsLists::ToString(EFriendsLists::InGamePlayers), ESearchCase::IgnoreCase))
170     Записывает в FriendsListFilter значение EFriendsLists::InGamePlayers
172   Иначе
172     Если (InFriendsListFilter.Equals(EFriendsLists::ToString(EFriendsLists::InGameAndSessionPlayers), ESearchCase::IgnoreCase))
174       Записывает в FriendsListFilter значение EFriendsLists::InGameAndSessionPlayers
176     Иначе
178       Записывает в FriendsListFilter значение EFriendsLists::Default
```

<a id="sym-555932"></a>

## FOnlineAsyncTaskSteamReadFriendsList::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.h, строка 184 · function

```
FString FOnlineAsyncTaskSteamReadFriendsList::ToString(void) const
```

AST · строки 184–187

```
186 Возвращает TEXT("FOnlineFriendsSteam::ReadFriendsList() async task completed successfully")
```

<a id="sym-555933"></a>

## FOnlineAsyncTaskSteamReadFriendsList::IsDone

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.h, строка 189 · function

```
bool FOnlineAsyncTaskSteamReadFriendsList::IsDone(void) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 189–192

```
191 Возвращает true
```

<a id="sym-555934"></a>

## FOnlineAsyncTaskSteamReadFriendsList::WasSuccessful

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.h, строка 194 · function

```
bool FOnlineAsyncTaskSteamReadFriendsList::WasSuccessful(void) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 194–197

```
196 Возвращает true
```

<a id="sym-555935"></a>

## FOnlineAsyncTaskSteamReadFriendsList::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.h, строка 199 · prototype

```
void FOnlineAsyncTaskSteamReadFriendsList::Finalize()
```

[Разбор связанной реализации](symbols-0556.md#sym-555898)

<a id="sym-555936"></a>

## FOnlineAsyncTaskSteamReadFriendsList::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineFriendsInterfaceSteam.h, строка 200 · prototype

```
void FOnlineAsyncTaskSteamReadFriendsList::TriggerDelegates(void)
```

[Разбор связанной реализации](symbols-0556.md#sym-555899)

<a id="sym-555937"></a>

## FOnlineIdentitySteam::FOnlineIdentitySteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.cpp, строка 13 · function

```
FOnlineIdentitySteam::FOnlineIdentitySteam(FOnlineSubsystemSteam * InSubsystem)
```

AST · строки 13–20

```
13 Инициализирует — : SteamUserPtr(NULL), SteamFriendsPtr(NULL), SteamSubsystem(InSubsystem)
18 Записывает в SteamUserPtr значение SteamUser()
19 Записывает в SteamFriendsPtr значение SteamFriends()
```

<a id="sym-555938"></a>

## FOnlineIdentitySteam::GetUserAccount

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.cpp, строка 22 · function

```
TSharedPtr<FUserOnlineAccount> FOnlineIdentitySteam::GetUserAccount(const FUniqueNetId & UserId) const
```

AST · строки 22–26

```
25 Возвращает NULL
```

<a id="sym-555939"></a>

## FOnlineIdentitySteam::GetAllUserAccounts

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.cpp, строка 27 · function

```
TArray<TSharedPtr<FUserOnlineAccount>> FOnlineIdentitySteam::GetAllUserAccounts() const
```

AST · строки 27–31

```
30 Возвращает TArray<TSharedPtr<FUserOnlineAccount> >()
```

<a id="sym-555940"></a>

## FOnlineIdentitySteam::Login

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.cpp, строка 33 · function

```
bool FOnlineIdentitySteam::Login(int32 LocalUserNum,const FOnlineAccountCredentials & AccountCredentials)
```

AST · строки 33–68

```
35 Объявляет — FString ErrorStr;
36 Если (LocalUserNum < MAX_LOCAL_PLAYERS)
39   Если (SteamUserPtr != NULL && // Login is handled by steam SteamUserPtr->BLoggedOn())
44     Вызывает TriggerOnLoginChangedDelegates(LocalUserNum)
46     Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, true, *FUniqueNetIdSteam::Create(SteamUserPtr->GetSteamID()), TEXT(""))
47     Возвращает true
49   Иначе
52     Записывает в ErrorStr значение TEXT("Not logged in or no connection.")
55 Иначе
58   Записывает в ErrorStr значение FString::Printf(TEXT("Invalid user %d"),LocalUserNum)
61 Если (!ErrorStr.IsEmpty())
63   Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("Failed Steam login. %s"), *ErrorStr)
64   Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdSteam::EmptyId(), ErrorStr)
67 Возвращает false
```

<a id="sym-555941"></a>

## FOnlineIdentitySteam::Logout

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.cpp, строка 70 · function

```
bool FOnlineIdentitySteam::Logout(int32 LocalUserNum)
```

AST · строки 70–74

```
72 Вызывает TriggerOnLogoutCompleteDelegates(LocalUserNum,false)
73 Возвращает false
```

<a id="sym-555942"></a>

## FOnlineIdentitySteam::AutoLogin

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.cpp, строка 76 · function

```
bool FOnlineIdentitySteam::AutoLogin(int32 LocalUserNum)
```

AST · строки 76–100

```
78 Если (!IsRunningDedicatedServer())
81   Если (SteamUserPtr != NULL && // Login is handled by steam SteamUserPtr->BLoggedOn())
86     Вызывает TriggerOnLoginChangedDelegates(LocalUserNum)
88     Объявляет — FString AuthToken = GetAuthToken(LocalUserNum);
89     Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, true, *FUniqueNetIdSteam::Create(SteamUserPtr->GetSteamID()), TEXT(""))
90     Возвращает true
92   Вызывает TriggerOnLoginCompleteDelegates(0, false, *FUniqueNetIdSteam::EmptyId(), TEXT("AutoLogin failed. Not logged in or no connection."))
93   Возвращает false
95 Иначе
98   Возвращает false
```

<a id="sym-555943"></a>

## FOnlineIdentitySteam::GetLoginStatus

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.cpp, строка 102 · function

```
ELoginStatus::Type FOnlineIdentitySteam::GetLoginStatus(int32 LocalUserNum) const
```

AST · строки 102–110

```
104 Если (LocalUserNum < MAX_LOCAL_PLAYERS && SteamUserPtr != NULL)
107   Возвращает SteamUserPtr->BLoggedOn() ? ELoginStatus::LoggedIn : ELoginStatus::NotLoggedIn
109 Возвращает ELoginStatus::NotLoggedIn
```

<a id="sym-555944"></a>

## FOnlineIdentitySteam::GetLoginStatus

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.cpp, строка 112 · function

```
ELoginStatus::Type FOnlineIdentitySteam::GetLoginStatus(const FUniqueNetId & UserId) const
```

Возвращает результат GetLoginStatus с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает GetLoginStatus(0)
```

<a id="sym-555945"></a>

## FOnlineIdentitySteam::GetUniquePlayerId

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.cpp, строка 117 · function

```
FUniqueNetIdPtr FOnlineIdentitySteam::GetUniquePlayerId(int32 LocalUserNum) const
```

AST · строки 117–125

```
119 Если (LocalUserNum < MAX_LOCAL_PLAYERS && SteamUserPtr != NULL)
122   Возвращает FUniqueNetIdSteam::Create(SteamUserPtr->GetSteamID())
124 Возвращает NULL
```

<a id="sym-555946"></a>

## FOnlineIdentitySteam::CreateUniquePlayerId

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.cpp, строка 127 · function

```
FUniqueNetIdPtr FOnlineIdentitySteam::CreateUniquePlayerId(uint8 * Bytes,int32 Size)
```

AST · строки 127–140

```
129 Если (Bytes && Size == sizeof(uint64))
131   Объявляет — uint64* RawUniqueId = (uint64*)Bytes;
132   Объявляет — CSteamID SteamId(*RawUniqueId);
133   Если (SteamId.IsValid())
135     Возвращает FUniqueNetIdSteam::Create(SteamId)
139 Возвращает NULL
```

<a id="sym-555947"></a>

## FOnlineIdentitySteam::CreateUniquePlayerId

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.cpp, строка 142 · function

```
FUniqueNetIdPtr FOnlineIdentitySteam::CreateUniquePlayerId(const FString & Str)
```

Возвращает результат FUniqueNetIdSteam::Create с аргументами Str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает FUniqueNetIdSteam::Create(Str)
```

<a id="sym-555948"></a>

## FOnlineIdentitySteam::GetPlayerNickname

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.cpp, строка 154 · function

```
FString FOnlineIdentitySteam::GetPlayerNickname(int32 LocalUserNum) const
```

AST · строки 154–163

```
156 Если (LocalUserNum < MAX_LOCAL_PLAYERS && SteamFriendsPtr != NULL)
159   Объявляет — const char* PersonaName = SteamFriendsPtr->GetPersonaName();
160   Возвращает FString(UTF8_TO_TCHAR(PersonaName))
162 Возвращает FString(TEXT(""))
```

<a id="sym-555949"></a>

## FOnlineIdentitySteam::GetPlayerNickname

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.cpp, строка 165 · function

```
FString FOnlineIdentitySteam::GetPlayerNickname(const FUniqueNetId & UserId) const
```

AST · строки 165–174

```
167 Объявляет — const FUniqueNetIdSteam& SteamId = (const FUniqueNetIdSteam&)UserId;
168 Если (SteamFriendsPtr != NULL)
170   Объявляет — FString PersonaName = UTF8_TO_TCHAR(SteamFriendsPtr->GetFriendPersonaName(SteamId));
171   Возвращает PersonaName
173 Возвращает FString(TEXT(""))
```

<a id="sym-555950"></a>

## FOnlineIdentitySteam::GetAuthToken

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.cpp, строка 183 · function

```
FString FOnlineIdentitySteam::GetAuthToken(int32 LocalUserNum) const
```

AST · строки 183–211

```
185 Объявляет — FString ResultToken;
186 Если (LocalUserNum < MAX_LOCAL_PLAYERS)
189   Если (SteamUserPtr != NULL && SteamUserPtr->BLoggedOn())
192     Объявляет — uint8 AuthToken[1024];
193     Объявляет — uint32 AuthTokenSize = 0;
194     Если (SteamUserPtr->GetAuthSessionTicket(AuthToken, UE_ARRAY_COUNT(AuthToken), &AuthTokenSize, nullptr) != k_HAuthTicketInvalid && AuthTokenSize > 0)
197       Записывает в ResultToken значение BytesToHex(AuthToken, AuthTokenSize)
198       Вызывает UE_LOG_ONLINE_IDENTITY(Log, TEXT("Obtained steam authticket"))
201       Вызывает FPlatformProcess::Sleep(0.1f)
203     Иначе
205       Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("Failed to acquire Steam auth session ticket for %d"), LocalUserNum)
210 Возвращает ResultToken
```

<a id="sym-555951"></a>

## FOnlineIdentitySteam::RevokeAuthToken

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.cpp, строка 213 · function

```
void FOnlineIdentitySteam::RevokeAuthToken(const FUniqueNetId & UserId,const FOnRevokeAuthTokenCompleteDelegate & Delegate)
```

AST · строки 213–221

```
215 Вызывает UE_LOG_ONLINE_IDENTITY(Display, TEXT("FOnlineIdentitySteam::RevokeAuthToken not implemented"))
216 Объявляет — FUniqueNetIdRef UserIdRef(UserId.AsShared());
217 Вызывает SteamSubsystem->ExecuteNextTick([UserIdRef, Delegate]() { Delegate.ExecuteIfBound(*UserIdRef, FOnlineError(FString(TEXT("RevokeAuthToken not implemented")))); })
```

<a id="sym-555952"></a>

## FOnlineIdentitySteam::RevokeAuthToken::__anon9f69157c0102

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.cpp, строка 218 · function

```
FOnlineIdentitySteam::RevokeAuthToken::__anon9f69157c0102()
```

Лямбда AST · строки 218–220

```
217 Захват лямбды — [UserIdRef, Delegate]
219 Вызывает Delegate.ExecuteIfBound(*UserIdRef, FOnlineError(FString(TEXT("RevokeAuthToken not implemented"))))
```

<a id="sym-555953"></a>

## FOnlineIdentitySteam::GetUserPrivilege

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.cpp, строка 223 · function

```
void FOnlineIdentitySteam::GetUserPrivilege(const FUniqueNetId & UserId,EUserPrivileges::Type Privilege,const FOnGetUserPrivilegeCompleteDelegate & Delegate,EShowPrivilegeResolveUI ShowResolveUI)
```

AST · строки 223–226

```
225 Вызывает Delegate.ExecuteIfBound(UserId, Privilege, (uint32)EPrivilegeResults::NoFailures)
```

<a id="sym-555954"></a>

## FOnlineIdentitySteam::GetPlatformUserIdFromUniqueNetId

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.cpp, строка 228 · function

```
FPlatformUserId FOnlineIdentitySteam::GetPlatformUserIdFromUniqueNetId(const FUniqueNetId & UniqueNetId) const
```

AST · строки 228–240

```
230 Цикл — for (int i = 0; i < MAX_LOCAL_PLAYERS; ++i)
232   Объявляет — auto CurrentUniqueId = GetUniquePlayerId(i);
233   Если (CurrentUniqueId.IsValid() && (*CurrentUniqueId == UniqueNetId))
235     Возвращает GetPlatformUserIdFromLocalUserNum(i)
239 Возвращает PLATFORMUSERID_NONE
```

<a id="sym-555955"></a>

## FOnlineIdentitySteam::GetAuthType

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.cpp, строка 242 · function

```
FString FOnlineIdentitySteam::GetAuthType() const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает TEXT("")
```

<a id="sym-555956"></a>

## FOnlineIdentitySteam::GetLinkedAccountAuthToken

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.cpp, строка 247 · function

```
void FOnlineIdentitySteam::GetLinkedAccountAuthToken(int32 LocalUserNum,const FString & InTokenType,const FOnGetLinkedAccountAuthTokenCompleteDelegate & Delegate) const
```

AST · строки 247–331

```
249 Объявляет — const TCHAR* AppTokenType = TEXT("App");
250 Объявляет — const TCHAR* SessionTokenType = TEXT("Session");
251 Объявляет — const TCHAR* WebAPITokenType = TEXT("WebAPI");
253 Объявляет — FString TokenType = InTokenType;
254 Если (TokenType.IsEmpty())
257   Записывает в TokenType значение AppTokenType
260   Вызывает GConfig->GetString(TEXT("OnlineSubsystemSteam"), TEXT("DefaultLinkedAccountAuthTokenType"), TokenType, GEngineIni)
263 Если (TokenType == AppTokenType)
265   Объявляет — TSharedRef<FDelegateHandle> DelegateHandle = MakeShared<FDelegateHandle>();
266   Записывает в *DelegateHandle значение SteamSubsystem->GetEncryptedAppTicketInterface()->OnEncryptedAppTicketResultDelegate.AddLambda([this, LocalUserNum, Delegate, DelegateHandle](bool bEncryptedDataAvailable, int32 ResultCode) { FExternalAuthToken ExternalToken; if (bEncryptedDataAvailable) { SteamSubsystem->GetEncryptedAppTicketInterface()->GetEncryptedAppTicket(ExternalToken.TokenData); } // Pass the info back to the original caller Delegate.ExecuteIfBound(LocalUserNum, ExternalToken.HasTokenData(), ExternalToken); SteamSubsystem->GetEncryptedAppTicketInterface()->OnEncryptedAppTicketResultDelegate.Remove(*DelegateHandle); })
277   Вызывает SteamSubsystem->GetEncryptedAppTicketInterface()->RequestEncryptedAppTicket(nullptr, 0)
279 Иначе
279   Если (TokenType == SessionTokenType)
281     Объявляет — FExternalAuthToken AuthToken;
282     Записывает в AuthToken.TokenString значение GetAuthToken(LocalUserNum)
283     Вызывает Delegate.ExecuteIfBound(LocalUserNum, AuthToken.HasTokenString(), AuthToken)
285   Иначе
285     Если (TokenType.StartsWith(WebAPITokenType))
287       Если (SteamUserPtr != NULL && SteamUserPtr->BLoggedOn())
290         Объявляет — FString RemoteServiceIdentity;
291         Если (!TokenType.Split(TEXT(":"), nullptr, &RemoteServiceIdentity))
293           Вызывает GConfig->GetString(TEXT("OnlineSubsystemSteam"), TEXT("DefaultRemoteServiceIdentity"), RemoteServiceIdentity, GEngineIni)
296         Если (RemoteServiceIdentity.IsEmpty())
298           Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("FOnlineIdentitySteam::GetLinkedAccountAuthToken DefaultRemoteServiceIdentity not set"))
299           Вызывает Delegate.ExecuteIfBound(LocalUserNum, false, FExternalAuthToken())
300           Завершает вызов без значения
303         Вызывает SteamSubsystem->GetAuthInterface()->GetAuthTicketForWebApi(RemoteServiceIdentity, FOnGetAuthTicketForWebApiCompleteDelegate::CreateLambda( [this, LocalUserNum, OnComplete = Delegate](uint32 AuthTicketHandle, const FString& TicketString) { FExternalAuthToken AuthToken; AuthToken.TokenString = TicketString; OnComplete.ExecuteIfBound(LocalUserNum, AuthToken.HasTokenString(), AuthToken); }))
311       Иначе
313         Если (SteamUserPtr == NULL)
315           Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("FOnlineIdentitySteam::GetLinkedAccountAuthToken failed because SteamUserPtr is NULL"))
317         Иначе
319           Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("FOnlineIdentitySteam::GetLinkedAccountAuthToken failed because User is not logged into Steam"))
323         Вызывает Delegate.ExecuteIfBound(LocalUserNum, false, FExternalAuthToken())
326     Иначе
328       Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("FOnlineIdentitySteam::GetLinkedAccountAuthToken TokenType=[%s] unknown"), *TokenType)
329       Вызывает Delegate.ExecuteIfBound(LocalUserNum, false, FExternalAuthToken())
```

<a id="sym-555957"></a>

## FOnlineIdentitySteam::GetLinkedAccountAuthToken::__anon9f69157c0202

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.cpp, строка 267 · function

```
FOnlineIdentitySteam::GetLinkedAccountAuthToken::__anon9f69157c0202(bool bEncryptedDataAvailable, int32 ResultCode)
```

Лямбда AST · строки 267–276

```
266 Захват лямбды — [this, LocalUserNum, Delegate, DelegateHandle]
268 Объявляет — FExternalAuthToken ExternalToken;
269 Если (bEncryptedDataAvailable)
271   Вызывает SteamSubsystem->GetEncryptedAppTicketInterface()->GetEncryptedAppTicket(ExternalToken.TokenData)
274 Вызывает Delegate.ExecuteIfBound(LocalUserNum, ExternalToken.HasTokenData(), ExternalToken)
275 Вызывает SteamSubsystem->GetEncryptedAppTicketInterface()->OnEncryptedAppTicketResultDelegate.Remove(*DelegateHandle)
```

<a id="sym-555958"></a>

## FOnlineIdentitySteam::GetLinkedAccountAuthToken::__anon9f69157c0302

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.cpp, строка 305 · function

```
FOnlineIdentitySteam::GetLinkedAccountAuthToken::__anon9f69157c0302(uint32 AuthTicketHandle, const FString& TicketString)
```

Лямбда AST · строки 305–309

```
304 Захват лямбды — [this, LocalUserNum, OnComplete = Delegate]
306 Объявляет — FExternalAuthToken AuthToken;
307 Записывает в AuthToken.TokenString значение TicketString
308 Вызывает OnComplete.ExecuteIfBound(LocalUserNum, AuthToken.HasTokenString(), AuthToken)
```

<a id="sym-555959"></a>

## FOnlineIdentitySteam::~FOnlineIdentitySteam

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.h, строка 28 · function

```
FOnlineIdentitySteam::~FOnlineIdentitySteam()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-555960"></a>

## FOnlineIdentitySteam::Login

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.h, строка 32 · prototype

```
bool FOnlineIdentitySteam::Login(int32 LocalUserNum,const FOnlineAccountCredentials & AccountCredentials)
```

[Разбор связанной реализации](symbols-0556.md#sym-555940)

<a id="sym-555961"></a>

## FOnlineIdentitySteam::Logout

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.h, строка 33 · prototype

```
bool FOnlineIdentitySteam::Logout(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0556.md#sym-555941)

<a id="sym-555962"></a>

## FOnlineIdentitySteam::AutoLogin

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.h, строка 34 · prototype

```
bool FOnlineIdentitySteam::AutoLogin(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0556.md#sym-555942)

<a id="sym-555963"></a>

## FOnlineIdentitySteam::GetUserAccount

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.h, строка 35 · prototype

```
TSharedPtr<FUserOnlineAccount> FOnlineIdentitySteam::GetUserAccount(const FUniqueNetId & UserId) const
```

[Разбор связанной реализации](symbols-0556.md#sym-555938)

<a id="sym-555964"></a>

## FOnlineIdentitySteam::GetAllUserAccounts

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.h, строка 36 · prototype

```
TArray<TSharedPtr<FUserOnlineAccount>> FOnlineIdentitySteam::GetAllUserAccounts() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555939)

<a id="sym-555965"></a>

## FOnlineIdentitySteam::GetUniquePlayerId

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.h, строка 37 · prototype

```
FUniqueNetIdPtr FOnlineIdentitySteam::GetUniquePlayerId(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0556.md#sym-555945)

<a id="sym-555966"></a>

## FOnlineIdentitySteam::CreateUniquePlayerId

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.h, строка 38 · prototype

```
FUniqueNetIdPtr FOnlineIdentitySteam::CreateUniquePlayerId(uint8 * Bytes,int32 Size)
```

[Разбор связанной реализации](symbols-0556.md#sym-555946)

<a id="sym-555967"></a>

## FOnlineIdentitySteam::CreateUniquePlayerId

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.h, строка 39 · prototype

```
FUniqueNetIdPtr FOnlineIdentitySteam::CreateUniquePlayerId(const FString & Str)
```

[Разбор связанной реализации](symbols-0556.md#sym-555947)

<a id="sym-555968"></a>

## FOnlineIdentitySteam::GetLoginStatus

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.h, строка 40 · prototype

```
ELoginStatus::Type FOnlineIdentitySteam::GetLoginStatus(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0556.md#sym-555943)

<a id="sym-555969"></a>

## FOnlineIdentitySteam::GetLoginStatus

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.h, строка 41 · prototype

```
ELoginStatus::Type FOnlineIdentitySteam::GetLoginStatus(const FUniqueNetId & UserId) const
```

[Разбор связанной реализации](symbols-0556.md#sym-555944)

<a id="sym-555970"></a>

## FOnlineIdentitySteam::GetPlayerNickname

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.h, строка 42 · prototype

```
FString FOnlineIdentitySteam::GetPlayerNickname(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0556.md#sym-555948)

<a id="sym-555971"></a>

## FOnlineIdentitySteam::GetPlayerNickname

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.h, строка 43 · prototype

```
FString FOnlineIdentitySteam::GetPlayerNickname(const FUniqueNetId & UserId) const
```

[Разбор связанной реализации](symbols-0556.md#sym-555949)

<a id="sym-555972"></a>

## FOnlineIdentitySteam::GetAuthToken

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.h, строка 44 · prototype

```
FString FOnlineIdentitySteam::GetAuthToken(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0556.md#sym-555950)

<a id="sym-555973"></a>

## FOnlineIdentitySteam::RevokeAuthToken

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.h, строка 45 · prototype

```
void FOnlineIdentitySteam::RevokeAuthToken(const FUniqueNetId & UserId,const FOnRevokeAuthTokenCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0556.md#sym-555951)

<a id="sym-555974"></a>

## FOnlineIdentitySteam::GetUserPrivilege

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.h, строка 46 · prototype

```
void FOnlineIdentitySteam::GetUserPrivilege(const FUniqueNetId & UserId,EUserPrivileges::Type Privilege,const FOnGetUserPrivilegeCompleteDelegate & Delegate,EShowPrivilegeResolveUI ShowResolveUI=EShowPrivilegeResolveUI::Default)
```

[Разбор связанной реализации](symbols-0556.md#sym-555953)

<a id="sym-555975"></a>

## FOnlineIdentitySteam::GetPlatformUserIdFromUniqueNetId

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.h, строка 47 · prototype

```
FPlatformUserId FOnlineIdentitySteam::GetPlatformUserIdFromUniqueNetId(const FUniqueNetId & UniqueNetId) const
```

[Разбор связанной реализации](symbols-0556.md#sym-555954)

<a id="sym-555976"></a>

## FOnlineIdentitySteam::GetAuthType

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.h, строка 48 · prototype

```
FString FOnlineIdentitySteam::GetAuthType() const
```

[Разбор связанной реализации](symbols-0556.md#sym-555955)

<a id="sym-555977"></a>

## FOnlineIdentitySteam::GetLinkedAccountAuthToken

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineIdentityInterfaceSteam.h, строка 49 · prototype

```
void FOnlineIdentitySteam::GetLinkedAccountAuthToken(int32 LocalUserNum,const FString & TokenType,const FOnGetLinkedAccountAuthTokenCompleteDelegate & Delegate) const
```

[Разбор связанной реализации](symbols-0556.md#sym-555956)

<a id="sym-555978"></a>

## GetLeaderboardStatName

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 16 · function

```
FString GetLeaderboardStatName(const FString & LeaderboardName,const FString & StatName)
```

AST · строки 16–19

```
18 Возвращает FString::Printf(TEXT("%s_%s"), *LeaderboardName, *StatName)
```

<a id="sym-555979"></a>

## ToSteamLeaderboardSortMethod

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 22 · function

```
ELeaderboardSortMethod ToSteamLeaderboardSortMethod(ELeaderboardSort::Type InSortMethod)
```

AST · строки 22–34

```
24 Выбор ветви — switch(InSortMethod)
26   Ветка ELeaderboardSort::Ascending
27     Возвращает k_ELeaderboardSortMethodAscending
28   Ветка ELeaderboardSort::Descending
29     Возвращает k_ELeaderboardSortMethodDescending
30   Ветка ELeaderboardSort::None
31   Ветка default
32     Возвращает k_ELeaderboardSortMethodNone
```

<a id="sym-555980"></a>

## FromSteamLeaderboardSortMethod

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 37 · function

```
ELeaderboardSort::Type FromSteamLeaderboardSortMethod(ELeaderboardSortMethod InSortMethod)
```

AST · строки 37–49

```
39 Выбор ветви — switch(InSortMethod)
41   Ветка k_ELeaderboardSortMethodAscending
42     Возвращает ELeaderboardSort::Ascending
43   Ветка k_ELeaderboardSortMethodDescending
44     Возвращает ELeaderboardSort::Descending
45   Ветка k_ELeaderboardSortMethodNone
46   Ветка default
47     Возвращает ELeaderboardSort::None
```

<a id="sym-555981"></a>

## ToSteamLeaderboardDisplayType

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 52 · function

```
ELeaderboardDisplayType ToSteamLeaderboardDisplayType(ELeaderboardFormat::Type InDisplayFormat)
```

AST · строки 52–64

```
54 Выбор ветви — switch(InDisplayFormat)
56   Ветка ELeaderboardFormat::Seconds
57     Возвращает k_ELeaderboardDisplayTypeTimeSeconds
58   Ветка ELeaderboardFormat::Milliseconds
59     Возвращает k_ELeaderboardDisplayTypeTimeMilliSeconds
60   Ветка ELeaderboardFormat::Number
61   Ветка default
62     Возвращает k_ELeaderboardDisplayTypeNumeric
```

<a id="sym-555982"></a>

## FromSteamLeaderboardDisplayType

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 67 · function

```
ELeaderboardFormat::Type FromSteamLeaderboardDisplayType(ELeaderboardDisplayType InDisplayFormat)
```

AST · строки 67–79

```
69 Выбор ветви — switch(InDisplayFormat)
71   Ветка k_ELeaderboardDisplayTypeTimeSeconds
72     Возвращает ELeaderboardFormat::Seconds
73   Ветка k_ELeaderboardDisplayTypeTimeMilliSeconds
74     Возвращает ELeaderboardFormat::Milliseconds
75   Ветка k_ELeaderboardDisplayTypeNumeric
76   Ветка default
77     Возвращает ELeaderboardFormat::Number
```

<a id="sym-555983"></a>

## FOnlineAsyncTaskSteamRequestUserStats::FOnlineAsyncTaskSteamRequestUserStats

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 96 · prototype

```
FOnlineAsyncTaskSteamRequestUserStats::FOnlineAsyncTaskSteamRequestUserStats()
```

Явное объявление · строки 96–96

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-555984"></a>

## FOnlineAsyncTaskSteamRequestUserStats::FOnlineAsyncTaskSteamRequestUserStats

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 100 · function

```
FOnlineAsyncTaskSteamRequestUserStats::FOnlineAsyncTaskSteamRequestUserStats(FOnlineSubsystemSteam * InSteamSubsystem,const FUniqueNetIdSteam & InUserId)
```

AST · строки 100–105

```
100 Инициализирует — : FOnlineAsyncTaskSteam(InSteamSubsystem, k_uAPICallInvalid), bInit(false), UserId(InUserId.AsShared())
104 Пустое тело функции.
```

<a id="sym-555985"></a>

## FOnlineAsyncTaskSteamRequestUserStats::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 110 · function

```
FString FOnlineAsyncTaskSteamRequestUserStats::ToString() const
```

AST · строки 110–113

```
112 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskSteamRequestUserStats bWasSuccessful: %d UserId: %s"), WasSuccessful(), *UserId->ToDebugString())
```

<a id="sym-555986"></a>

## FOnlineAsyncTaskSteamRequestUserStats::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 119 · function

```
void FOnlineAsyncTaskSteamRequestUserStats::Tick()
```

AST · строки 119–152

```
121 Если (!bInit)
123   Объявляет — ISteamUserStats* SteamUserStatsPtr = SteamUserStats();
124   Вызывает check(SteamUserStatsPtr)
125   Записывает в CallbackHandle значение SteamUserStatsPtr->RequestUserStats(*(uint64*)UserId->GetBytes())
126   Записывает в bInit значение true
129 Если (CallbackHandle != k_uAPICallInvalid)
131   Объявляет — ISteamUtils* SteamUtilsPtr = SteamUtils();
132   Вызывает check(SteamUtilsPtr)
133   Объявляет — bool bFailedCall = false;
136   Записывает в bIsComplete значение SteamUtilsPtr->IsAPICallCompleted(CallbackHandle, &bFailedCall) ? true : false
137   Если (bIsComplete)
139     Объявляет — bool bFailedResult;
141     Объявляет — bool bSuccessCallResult = SteamUtilsPtr->GetAPICallResult(CallbackHandle, &CallbackResults, sizeof(CallbackResults), CallbackResults.k_iCallback, &bFailedResult);
142     Записывает в bWasSuccessful значение (bSuccessCallResult ? true : false) && (!bFailedCall ? true : false) && (!bFailedResult ? true : false)
147 Иначе
149   Записывает в bWasSuccessful значение false
150   Записывает в bIsComplete значение false
```

<a id="sym-555987"></a>

## FOnlineAsyncTaskSteamRequestUserStats::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 158 · function

```
void FOnlineAsyncTaskSteamRequestUserStats::Finalize()
```

AST · строки 158–192

```
160 Вызывает FOnlineAsyncTaskSteam::Finalize()
162 Если (bWasSuccessful)
164   Объявляет — const CGameID GameID(Subsystem->GetSteamAppId());
165   Если (GameID.ToUint64() == CallbackResults.m_nGameID)
167     Вызывает check(CallbackResults.m_steamIDUser == *UserId)
168     Если (CallbackResults.m_eResult != k_EResultOK)
170       Если (CallbackResults.m_eResult == k_EResultFail)
172         Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("Failed to obtain steam user stats, user: %s has no stats entries"), *UserId->ToDebugString())
174       Иначе
176         Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("Failed to obtain steam user stats, user: %s error: %s"), *UserId->ToDebugString(), *SteamResultString(CallbackResults.m_eResult))
181     Записывает в bWasSuccessful значение (CallbackResults.m_eResult == k_EResultOK) ? true : false
183   Иначе
185     Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("Obtained steam user stats, but for wrong game! Ignoring."))
188 Иначе
190   Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("Failed to obtain steam user stats, user: %s error: unknown"), *UserId->ToDebugString())
```

<a id="sym-555988"></a>

## FOnlineAsyncTaskSteamUpdateStats::FOnlineAsyncTaskSteamUpdateStats

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 211 · prototype

```
FOnlineAsyncTaskSteamUpdateStats::FOnlineAsyncTaskSteamUpdateStats()
```

Явное объявление · строки 211–211

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-555989"></a>

## FOnlineAsyncTaskSteamUpdateStats::FOnlineAsyncTaskSteamUpdateStats

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 214 · function

```
FOnlineAsyncTaskSteamUpdateStats::FOnlineAsyncTaskSteamUpdateStats(FOnlineSubsystemSteam * InSteamSubsystem,const FUniqueNetIdSteam & InUserId,const FStatPropertyArray & InStats)
```

AST · строки 214–220

```
214 Инициализирует — : FOnlineAsyncTaskSteam(InSteamSubsystem, k_uAPICallInvalid), bInit(false), UserId(InUserId.AsShared()), Stats(InStats)
219 Пустое тело функции.
```

<a id="sym-555990"></a>

## FOnlineAsyncTaskSteamUpdateStats::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 225 · function

```
FString FOnlineAsyncTaskSteamUpdateStats::ToString() const
```

AST · строки 225–228

```
227 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskSteamUpdateStats bWasSuccessful: %d User: %s"), WasSuccessful(), *UserId->ToDebugString())
```

<a id="sym-555991"></a>

## FOnlineAsyncTaskSteamUpdateStats::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 234 · function

```
void FOnlineAsyncTaskSteamUpdateStats::Tick()
```

AST · строки 234–307

```
236 Если (!bInit)
239   Записывает в CallbackHandle значение SteamUserStats()->RequestUserStats(*UserId)
240   Записывает в bInit значение true
243 Если (CallbackHandle != k_uAPICallInvalid)
245   Объявляет — ISteamUtils* SteamUtilsPtr = SteamUtils();
246   Объявляет — bool bFailedCall = false;
249   Записывает в bIsComplete значение SteamUtilsPtr->IsAPICallCompleted(CallbackHandle, &bFailedCall) ? true : false
250   Если (bIsComplete)
252     Объявляет — bool bFailedResult;
254     Объявляет — bool bSuccessCallResult = SteamUtilsPtr->GetAPICallResult(CallbackHandle, &CallbackResults, sizeof(CallbackResults), CallbackResults.k_iCallback, &bFailedResult);
255     Записывает в bWasSuccessful значение (bSuccessCallResult ? true : false) && (!bFailedCall ? true : false) && (!bFailedResult ? true : false) && ((CallbackResults.m_eResult == k_EResultOK) ? true : false)
260     Если (bWasSuccessful)
263       Объявляет — ISteamUserStats* SteamUserStatsPtr = SteamUserStats();
264       Вызывает check(SteamUserStatsPtr)
265       Цикл — for (FStatPropertyArray::TConstIterator It(Stats); It; ++It)
267         Объявляет — bool bSuccess = false;
268         Объявляет — const FString StatName = It.Key();
269         Объявляет — const FVariantData& Stat = It.Value();
271         Выбор ветви — switch (Stat.GetType())
273           Ветка EOnlineKeyValuePairDataType::Int32
275             Объявляет — int32 Value;
276             Вызывает Stat.GetValue(Value)
277             Записывает в bSuccess значение SteamUserStatsPtr->SetStat(TCHAR_TO_UTF8(*StatName), Value) ? true : false
278             Выходит из ближайшего цикла или switch — break;
281           Ветка EOnlineKeyValuePairDataType::Float
283             Объявляет — float Value;
284             Вызывает Stat.GetValue(Value)
285             Записывает в bSuccess значение SteamUserStatsPtr->SetStat(TCHAR_TO_UTF8(*StatName), Value) ? true : false
286             Выходит из ближайшего цикла или switch — break;
288           Ветка default
289             Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("Skipping unsuppported key value pair uploading to Steam %s=%s"), *StatName, *Stat.ToString())
290             Выходит из ближайшего цикла или switch — break;
293         Если (!bSuccess)
295           Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("Failure to write key value pair when uploading to Steam %s=%s"), *StatName, *Stat.ToString())
296           Записывает в bWasSuccessful значение false
302 Иначе
304   Записывает в bWasSuccessful значение false
305   Записывает в bIsComplete значение true
```

<a id="sym-555992"></a>

## FOnlineAsyncTaskSteamRetrieveStats::FOnlineAsyncTaskSteamRetrieveStats

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 329 · prototype

```
FOnlineAsyncTaskSteamRetrieveStats::FOnlineAsyncTaskSteamRetrieveStats()
```

Явное объявление · строки 329–329

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-555993"></a>

## FOnlineAsyncTaskSteamRetrieveStats::FOnlineAsyncTaskSteamRetrieveStats

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 333 · function

```
FOnlineAsyncTaskSteamRetrieveStats::FOnlineAsyncTaskSteamRetrieveStats(FOnlineSubsystemSteam * InSteamSubsystem,const FUniqueNetIdSteam & InUserId,const FOnlineLeaderboardReadRef & InReadObject,bool bInShouldTriggerDelegates)
```

AST · строки 333–340

```
333 Инициализирует — : FOnlineAsyncTaskSteam(InSteamSubsystem, k_uAPICallInvalid), bInit(false), UserId(InUserId.AsShared()), ReadObject(InReadObject), bShouldTriggerDelegates(bInShouldTriggerDelegates)
339 Пустое тело функции.
```

<a id="sym-555994"></a>

## FOnlineAsyncTaskSteamRetrieveStats::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 345 · function

```
FString FOnlineAsyncTaskSteamRetrieveStats::ToString() const
```

AST · строки 345–348

```
347 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskSteamRetrieveStats bWasSuccessful: %d UserId: %s"), WasSuccessful(), *UserId->ToDebugString())
```

<a id="sym-555995"></a>

## FOnlineAsyncTaskSteamRetrieveStats::Tick

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 354 · function

```
void FOnlineAsyncTaskSteamRetrieveStats::Tick()
```

AST · строки 354–385

```
356 Если (!bInit)
359   Записывает в CallbackHandle значение SteamUserStats()->RequestUserStats(*UserId)
360   Записывает в bInit значение true
363 Если (CallbackHandle != k_uAPICallInvalid)
365   Объявляет — ISteamUtils* SteamUtilsPtr = SteamUtils();
366   Объявляет — bool bFailedCall = false;
369   Записывает в bIsComplete значение SteamUtilsPtr->IsAPICallCompleted(CallbackHandle, &bFailedCall) ? true : false
370   Если (bIsComplete)
372     Объявляет — bool bFailedResult;
374     Объявляет — bool bSuccessCallResult = SteamUtilsPtr->GetAPICallResult(CallbackHandle, &CallbackResults, sizeof(CallbackResults), CallbackResults.k_iCallback, &bFailedResult);
375     Записывает в bWasSuccessful значение (bSuccessCallResult ? true : false) && (!bFailedCall ? true : false) && (!bFailedResult ? true : false)
380 Иначе
382   Записывает в bWasSuccessful значение false
383   Записывает в bIsComplete значение true
```

<a id="sym-555996"></a>

## FOnlineAsyncTaskSteamRetrieveStats::Finalize

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 391 · function

```
void FOnlineAsyncTaskSteamRetrieveStats::Finalize()
```

AST · строки 391–462

```
393 Вызывает FOnlineAsyncTaskSteam::Finalize()
395 Объявляет — ISteamUserStats* SteamUserStatsPtr = SteamUserStats();
396 Вызывает check(SteamUserStatsPtr)
398 Объявляет — FOnlineStatsRow* UserRow = ReadObject->FindPlayerRecord(*UserId);
399 Если (UserRow == NULL)
401   Объявляет — const FString NickName(UTF8_TO_TCHAR(SteamFriends()->GetFriendPersonaName(*UserId)));
402   Записывает в UserRow значение new (ReadObject->Rows) FOnlineStatsRow(NickName, UserId)
405 Если (bWasSuccessful)
407   Если (CallbackResults.m_eResult != k_EResultOK)
410     Объявляет — FVariantData EmptyData;
411     Цикл — for (int32 StatIdx = 0; StatIdx < ReadObject->ColumnMetadata.Num(); StatIdx++)
413       Объявляет — const FColumnMetaData& ColumnMeta = ReadObject->ColumnMetadata[StatIdx];
414       Вызывает UserRow->Columns.Add(ColumnMeta.ColumnName, EmptyData)
417   Иначе
419     Цикл — for (int32 StatIdx = 0; StatIdx < ReadObject->ColumnMetadata.Num(); StatIdx++)
421       Объявляет — const FColumnMetaData& ColumnMeta = ReadObject->ColumnMetadata[StatIdx];
422       Объявляет — const FString LeaderboardStat = GetLeaderboardStatName(ReadObject->LeaderboardName, ColumnMeta.ColumnName);
423       Объявляет — const FString StatName = LeaderboardStat;
425       Объявляет — bool bSuccess = false;
426       Объявляет — FVariantData* LastColumn = NULL;
427       Выбор ветви — switch (ColumnMeta.DataType)
429         Ветка EOnlineKeyValuePairDataType::Int32
431           Объявляет — int32 Value;
432           Записывает в bSuccess значение SteamUserStatsPtr->GetUserStat(*UserId, TCHAR_TO_UTF8(*StatName), &Value) ? true : false
433           Записывает в LastColumn значение &(UserRow->Columns.Add(ColumnMeta.ColumnName, FVariantData(Value)))
434           Выходит из ближайшего цикла или switch — break;
437         Ветка EOnlineKeyValuePairDataType::Float
439           Объявляет — float Value;
440           Записывает в bSuccess значение SteamUserStatsPtr->GetUserStat(*UserId, TCHAR_TO_UTF8(*StatName), &Value) ? true : false
441           Записывает в LastColumn значение &(UserRow->Columns.Add(ColumnMeta.ColumnName, FVariantData(Value)))
442           Выходит из ближайшего цикла или switch — break;
444         Ветка default
445           Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("Unsupported key value pair during retrieval from Steam %s"), *StatName)
446           Записывает в LastColumn значение &(UserRow->Columns.Add(ColumnMeta.ColumnName, FVariantData()))
447           Выходит из ближайшего цикла или switch — break;
450       Если (!bSuccess)
452         Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("Failure to read key value pair during retrieval from Steam %s"), *StatName)
453         Вызывает LastColumn->Empty()
454         Записывает в bWasSuccessful значение false
461 Записывает в ReadObject->ReadState значение (bWasSuccessful && ReadObject->ReadState != EOnlineAsyncTaskState::Failed) ? EOnlineAsyncTaskState::Done : EOnlineAsyncTaskState::Failed
```

<a id="sym-555997"></a>

## FOnlineAsyncTaskSteamRetrieveStats::TriggerDelegates

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 467 · function

```
void FOnlineAsyncTaskSteamRetrieveStats::TriggerDelegates()
```

AST · строки 467–476

```
469 Вызывает FOnlineAsyncTaskSteam::TriggerDelegates()
471 Если (bShouldTriggerDelegates)
473   Объявляет — FOnlineLeaderboardsSteamPtr Leaderboards = StaticCastSharedPtr<FOnlineLeaderboardsSteam>(Subsystem->GetLeaderboardsInterface());
474   Вызывает Leaderboards->TriggerOnLeaderboardReadCompleteDelegates(ReadObject->ReadState == EOnlineAsyncTaskState::Done ? true : false)
```

<a id="sym-555998"></a>

## FOnlineAsyncTaskSteamGetAchievements::FOnlineAsyncTaskSteamGetAchievements

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 499 · prototype

```
FOnlineAsyncTaskSteamGetAchievements::FOnlineAsyncTaskSteamGetAchievements()
```

Явное объявление · строки 499–499

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-555999"></a>

## FOnlineAsyncTaskSteamGetAchievements::FOnlineAsyncTaskSteamGetAchievements

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 503 · function

```
FOnlineAsyncTaskSteamGetAchievements::FOnlineAsyncTaskSteamGetAchievements(FOnlineSubsystemSteam * InSteamSubsystem,const FUniqueNetIdSteam & InUserId,const FOnQueryAchievementsCompleteDelegate & InAchievementDelegate)
```

AST · строки 503–512

```
506 Инициализирует — : FOnlineAsyncTaskSteam(InSteamSubsystem, k_uAPICallInvalid), bInit(false), UserId(InUserId.AsShared()), AchievementDelegate(InAchievementDelegate)
511 Пустое тело функции.
```

<a id="sym-556000"></a>

## FOnlineAsyncTaskSteamGetAchievements::ToString

Plugins/Online/OnlineSubsystemSteam/Source/Private/OnlineLeaderboardInterfaceSteam.cpp, строка 517 · function

```
FString FOnlineAsyncTaskSteamGetAchievements::ToString() const
```

AST · строки 517–520

```
519 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskSteamGetAchievements bWasSuccessful: %d UserId: %s"), WasSuccessful(), *UserId->ToDebugString())
```

