
// ==== sub_14001A310 @ 14001a310 
int *__fastcall sub_14001A310(__int64 a1)
{
  __int64 v2; // rcx
  const char *v4; // rbx
  const char *v5; // rax
  const char *v6; // r8

  if ( dword_140111638 > *(_DWORD *)(*((_QWORD *)NtCurrentTeb()->ThreadLocalStoragePointer + (unsigned int)TlsIndex)
                                   + 56LL) )
  {
    Init_thread_header(&dword_140111638);
    if ( dword_140111638 == -1 )
    {
      dword_140111620 = -1;
      qword_140111628 = 0;
      qword_140111630 = 0;
      Init_thread_footer(&dword_140111638);
    }
  }
  v2 = *(_DWORD *)(a1 + 28) & 0x3F;
  if ( (_DWORD)v2 == 1 )
    return *(int **)(a1 + 8);
  v4 = (const char *)sub_14003E690(v2);
  v5 = (const char *)sub_14003E690(1);
  v6 = (const char *)&unk_1400EB742;
  if ( *(_QWORD *)(a1 + 32) )
    v6 = *(const char **)(a1 + 32);
  Msg(" * Requested DmAttribute of value of type \"%s\" From DmAttribute \"%s\" which is type \"%s\"\n", v5, v6, v4);
  return &dword_140111620;
}

// ==== sub_14001B0E0 @ 14001b0e0 
__int64 __fastcall sub_14001B0E0(__int64 a1)
{
  __int64 result; // rax
  __int64 v2; // rdi
  __int64 v4; // rsi
  __int64 v5; // rbx
  bool v6; // zf

  result = (unsigned int)(*(_DWORD *)a1 - 1);
  v2 = (int)result;
  if ( *(_DWORD *)a1 - 1 >= 0 )
  {
    v4 = 24LL * (int)result;
    do
    {
      v5 = *(_QWORD *)(a1 + 8);
      v6 = (*(_DWORD *)(v4 + v5 + 20) & 0xC0000000) == 0;
      *(_DWORD *)(v4 + v5) = 0;
      if ( v6 )
      {
        if ( *(_QWORD *)(v4 + v5 + 8) )
        {
          result = (*(__int64 (__fastcall **)(_QWORD))(*g_pMemAlloc + 24LL))(g_pMemAlloc);
          *(_QWORD *)(v4 + v5 + 8) = 0;
        }
        *(_DWORD *)(v4 + v5 + 16) = 0;
        if ( (*(_DWORD *)(v4 + v5 + 20) & 0xC0000000) == 0 )
        {
          if ( *(_QWORD *)(v4 + v5 + 8) )
          {
            result = (*(__int64 (__fastcall **)(_QWORD))(*g_pMemAlloc + 24LL))(g_pMemAlloc);
            *(_QWORD *)(v4 + v5 + 8) = 0;
          }
          *(_DWORD *)(v4 + v5 + 16) = 0;
        }
      }
      v4 -= 24;
      --v2;
    }
    while ( v2 >= 0 );
  }
  *(_DWORD *)a1 = 0;
  if ( (*(_DWORD *)(a1 + 20) & 0xC0000000) == 0 )
  {
    if ( *(_QWORD *)(a1 + 8) )
    {
      result = (*(__int64 (__fastcall **)(_QWORD))(*g_pMemAlloc + 24LL))(g_pMemAlloc);
      *(_QWORD *)(a1 + 8) = 0;
    }
    *(_DWORD *)(a1 + 16) = 0;
    if ( (*(_DWORD *)(a1 + 20) & 0xC0000000) == 0 )
    {
      if ( *(_QWORD *)(a1 + 8) )
      {
        result = (*(__int64 (__fastcall **)(_QWORD))(*g_pMemAlloc + 24LL))(g_pMemAlloc);
        *(_QWORD *)(a1 + 8) = 0;
      }
      *(_DWORD *)(a1 + 16) = 0;
    }
  }
  return result;
}

// ==== sub_14001D720 @ 14001d720 
int __fastcall sub_14001D720(__int64 a1, unsigned int a2, int a3)
{
  unsigned int *v6; // rax
  __int64 i; // rdi
  __int64 v8; // rax
  __int64 v9; // rdi
  _QWORD *v10; // rdi
  __int64 v11; // rdx
  __int64 v12; // rdx
  int *v13; // r8
  unsigned __int64 v14; // rax
  __int64 v15; // rcx
  __int64 v16; // rax
  __int64 v17; // r14
  int v18; // ecx
  char v19; // bp
  __int64 v20; // rax
  int v21; // r8d
  __int128 v22; // xmm0
  __int64 v23; // r14
  void *v24; // rax
  int v25; // eax
  __int64 v26; // rcx
  unsigned int v27; // edi
  __int64 v28; // rdx
  int v29; // ecx
  __int64 v30; // rdx
  unsigned int v32; // [rsp+20h] [rbp-58h] BYREF
  _BYTE v33[16]; // [rsp+28h] [rbp-50h] BYREF
  int v34; // [rsp+38h] [rbp-40h]
  int v35; // [rsp+3Ch] [rbp-3Ch]
  char v36; // [rsp+40h] [rbp-38h]
  __int128 v37; // [rsp+48h] [rbp-30h]
  void *v38; // [rsp+98h] [rbp+20h] BYREF

  LODWORD(v6) = (*((__int64 (__fastcall **)(__int64 (__fastcall ***)()))*off_14010A048[0] + 11))(off_14010A048[0]);
  if ( (unsigned int)v6 <= 1 && a2 != -1 )
  {
    for ( i = (*(__int64 (__fastcall **)(void *, _QWORD))(*(_QWORD *)off_14010A040 + 960LL))(off_14010A040, a2);
          i;
          i = (*(__int64 (__fastcall **)(void *, __int64))(*(_QWORD *)off_14010A040 + 968LL))(off_14010A040, i) )
    {
      v8 = (*(__int64 (__fastcall **)(void *, __int64))(*(_QWORD *)off_14010A040 + 744LL))(off_14010A040, i);
      if ( v8 )
        sub_14004B7E0(v8);
    }
    LODWORD(v6) = a2 & 0x7FFFFF;
    if ( (a2 & 0x7FFFFF) < *(_DWORD *)(a1 + 136) )
    {
      v9 = *(_QWORD *)(a1 + 144) + 16LL * (unsigned int)v6;
      LODWORD(v6) = a2 >> 23;
      if ( (*(_DWORD *)v9 & 0x7FFFFFFF) == a2 >> 23 && *(int *)v9 >= 0 )
      {
        if ( v9 )
        {
          v10 = *(_QWORD **)(v9 + 8);
          if ( v10 )
          {
            sub_14002BFA0(v10);
            LOBYTE(v11) = 1;
            sub_14002B3C0(v10, v11);
            if ( (unsigned __int8)sub_14001E7A0(a1 + 456, v10 + 1, &v38, &v32) )
            {
              v14 = v32 | ((_DWORD)v38 << 16);
              if ( (_DWORD)v14 != -1 )
              {
                v13 = (int *)(*(_QWORD *)(a1 + 464) + 24 * (v14 >> 16));
                v15 = *v13;
                if ( (unsigned __int16)v32 < (int)v15 && (int)v15 > 0 )
                {
                  if ( (unsigned __int16)v32 != (_DWORD)v15 - 1 )
                  {
                    v12 = *((_QWORD *)v13 + 1);
                    *(_DWORD *)(v12 + 4LL * (unsigned __int16)v32) = *(_DWORD *)(v12 + 4 * v15 - 4);
                  }
                  --*v13;
                }
              }
            }
            v16 = sub_14002A770(v10, v12, v13);
            v17 = v16;
            if ( a3
              && (a3 != 2
               || *(_DWORD *)(v16 + 16) != -1
               || (v18 = *(_DWORD *)(v16 + 4), (v18 & 0xFFC00) != 0)
               || (v18 & 0x3FF00000) != 0
               || (v18 & 0x3FF) != 0) )
            {
              v19 = 0;
              v20 = (*(__int64 (__fastcall **)(__int64, _QWORD))(*(_QWORD *)a1 + 192LL))(a1, a2);
              v21 = *(_DWORD *)(v17 + 4);
              v22 = *(_OWORD *)(v17 + 16);
              v34 = *(_DWORD *)v17;
              v35 ^= ((unsigned __int16)v35
                    ^ (unsigned __int16)v21)
                   & 0x3FF
                   ^ (v35
                    ^ ((unsigned __int16)v35
                     ^ (unsigned __int16)v21)
                    & 0x3FF
                    ^ v21)
                   & 0xFFC00
                   ^ (v35
                    ^ ((unsigned __int16)v35
                     ^ (unsigned __int16)v21)
                    & 0x3FF
                    ^ (v35
                     ^ ((unsigned __int16)v35
                      ^ (unsigned __int16)v21)
                     & 0x3FF
                     ^ v21)
                    & 0xFFC00
                    ^ v21)
                   & 0x3FF00000;
              v36 ^= (*(_BYTE *)(v17 + 8) ^ v36) & 1;
              v37 = v22;
              CopyUniqueId(v20, v33);
              sub_1400212C0(a1 + 504, v33);
            }
            else
            {
              v19 = 1;
            }
            if ( (*(_BYTE *)(a1 + 392) & 4) != 0 )
            {
              v23 = *(_QWORD *)(a1 + 80);
            }
            else
            {
              v24 = (void *)v10[10];
              if ( !v24 )
                v24 = &unk_1400EB742;
              v38 = v24;
              v25 = sub_14001A180(a1 + 88, &v38, a1 + 88);
              if ( v25 == -1 )
              {
                v23 = *(_QWORD *)(a1 + 80);
              }
              else
              {
                if ( (*(_DWORD *)(a1 + 100) & 0x7FFFFFFF) != 0 )
                  v26 = *(_QWORD *)(a1 + 104);
                else
                  v26 = 0;
                v23 = *(_QWORD *)(*(_QWORD *)(32LL * v25 + v26 + 24) + 32LL);
              }
            }
            (*(void (__fastcall **)(_QWORD *))(*v10 + 88LL))(v10);
            sub_14002C1E0(v10);
            (*(void (__fastcall **)(__int64, _QWORD))(*(_QWORD *)v23 + 8LL))(v23, a2);
            LODWORD(v6) = *(_DWORD *)(a1 + 136);
            v27 = a2 & 0x7FFFFF;
            if ( v19 )
            {
              if ( v27 < (unsigned int)v6 )
              {
                v28 = *(_QWORD *)(a1 + 144) + 16LL * v27;
                v29 = *(_DWORD *)v28 ^ (*(_DWORD *)v28 ^ (*(_DWORD *)v28 + 1)) & 0x7FFFFFFF;
                *(_DWORD *)v28 = v29;
                if ( v29 >= 0 )
                {
                  *(_DWORD *)v28 = v29 | 0x80000000;
                  --*(_DWORD *)(a1 + 128);
                }
                LODWORD(v6) = *(_DWORD *)v28 & 0x7FFFFFFF;
                *(_QWORD *)(v28 + 8) = 0;
                if ( (unsigned int)v6 < 0xFF )
                {
                  v6 = (unsigned int *)sub_14001C5C0(a1 + 160);
                  *v6 = v27;
                }
              }
              *(_DWORD *)(a1 + 356) |= 0x1000u;
            }
            else
            {
              if ( v27 < (unsigned int)v6 )
              {
                v30 = *(_QWORD *)(a1 + 144) + 16LL * v27;
                if ( (*(_DWORD *)v30 & 0x7FFFFFFF) == a2 >> 23 )
                {
                  if ( v30 )
                  {
                    if ( *(int *)v30 < 0 )
                    {
                      ++*(_DWORD *)(a1 + 128);
                      *(_DWORD *)v30 &= ~0x80000000;
                    }
                    *(_QWORD *)(v30 + 8) = 0;
                  }
                }
              }
              LODWORD(v6) = (*(__int64 (__fastcall **)(__int64, _QWORD))(*(_QWORD *)a1 + 928LL))(a1, a2);
            }
          }
        }
      }
    }
  }
  return (int)v6;
}

// ==== sub_14001E7A0 @ 14001e7a0 
char __fastcall sub_14001E7A0(__int64 a1, __int64 a2, int *a3, _DWORD *a4)
{
  unsigned int v6; // edx
  unsigned int v7; // eax
  int v8; // edx
  int v9; // esi
  __int64 v10; // rax
  __int64 v11; // rbp
  __int64 v12; // r14
  __int64 v13; // rdi
  _BYTE *v14; // rax

  v6 = (1540483477
      * ((1540483477
        * ((1540483477
          * ((1540483477 * ((1540483477 * *(_DWORD *)a2) ^ ((unsigned int)(1540483477 * *(_DWORD *)a2) >> 24)))
           ^ 0xBE0ADC34))
         ^ (1540483477 * ((1540483477 * *(_DWORD *)(a2 + 4)) ^ ((unsigned int)(1540483477 * *(_DWORD *)(a2 + 4)) >> 24)))))
       ^ (1540483477 * ((1540483477 * *(_DWORD *)(a2 + 8)) ^ ((unsigned int)(1540483477 * *(_DWORD *)(a2 + 8)) >> 24)))))
     ^ (1540483477 * ((1540483477 * *(_DWORD *)(a2 + 12)) ^ ((unsigned int)(1540483477 * *(_DWORD *)(a2 + 12)) >> 24)));
  v7 = (1540483477 * (v6 ^ (v6 >> 13))) ^ ((1540483477 * (v6 ^ (v6 >> 13))) >> 15);
  if ( *(_BYTE *)(a1 + 40) )
    v8 = v7 & *(_DWORD *)(a1 + 44);
  else
    v8 = v7 % *(_DWORD *)a1;
  *a3 = v8;
  v9 = 0;
  v10 = *(_QWORD *)(a1 + 8);
  v11 = *(int *)(v10 + 24LL * v8);
  v12 = v10 + 24LL * v8;
  if ( v11 <= 0 )
    return 0;
  v13 = 0;
  while ( 1 )
  {
    v14 = (_BYTE *)(*(__int64 (__fastcall **)(void *, _QWORD))(*(_QWORD *)off_14010A040 + 168LL))(
                     off_14010A040,
                     *(unsigned int *)(*(_QWORD *)(v12 + 8) + 4 * v13));
    if ( v14 )
    {
      if ( *(_BYTE *)a2 == v14[8]
        && *(_BYTE *)(a2 + 1) == v14[9]
        && *(_BYTE *)(a2 + 2) == v14[10]
        && *(_BYTE *)(a2 + 3) == v14[11]
        && *(_BYTE *)(a2 + 4) == v14[12]
        && *(_BYTE *)(a2 + 5) == v14[13]
        && *(_BYTE *)(a2 + 6) == v14[14]
        && *(_BYTE *)(a2 + 7) == v14[15]
        && *(_BYTE *)(a2 + 8) == v14[16]
        && *(_BYTE *)(a2 + 9) == v14[17]
        && *(_BYTE *)(a2 + 10) == v14[18]
        && *(_BYTE *)(a2 + 11) == v14[19]
        && *(_BYTE *)(a2 + 12) == v14[20]
        && *(_BYTE *)(a2 + 13) == v14[21]
        && *(_BYTE *)(a2 + 14) == v14[22]
        && *(_BYTE *)(a2 + 15) == v14[23] )
      {
        break;
      }
    }
    ++v9;
    if ( ++v13 >= v11 )
      return 0;
  }
  *a4 = v9;
  return 1;
}

// ==== sub_14001FB70 @ 14001fb70 
__int64 __fastcall sub_14001FB70(__int64 a1, __int64 a2)
{
  unsigned int v5; // eax
  int v6; // edi
  int v7; // ebx
  __int64 v8; // rax
  int v9; // r14d
  __int64 v10; // r12
  unsigned int v11; // edi
  unsigned int v12; // eax
  unsigned int v13; // ebx
  _BYTE v14[16]; // [rsp+20h] [rbp-39h] BYREF
  unsigned __int64 v15; // [rsp+30h] [rbp-29h]
  __int64 v16; // [rsp+38h] [rbp-21h]
  int v17; // [rsp+40h] [rbp-19h]
  __int64 v18; // [rsp+48h] [rbp-11h]
  _BYTE v19[16]; // [rsp+50h] [rbp-9h] BYREF
  unsigned int v20; // [rsp+60h] [rbp+7h]
  int v21; // [rsp+64h] [rbp+Bh]
  char v22; // [rsp+68h] [rbp+Fh]
  __int128 v23; // [rsp+70h] [rbp+17h]
  int v24; // [rsp+C0h] [rbp+67h] BYREF
  int v25; // [rsp+D0h] [rbp+77h] BYREF

  if ( sub_14001E7A0(a1 + 456, a2, &v24, &v25) && (v25 | (v24 << 16)) != 0xFFFFFFFF )
    return *(unsigned int *)(*(_QWORD *)(*(_QWORD *)(a1 + 464) + 8LL) + 4LL * (unsigned __int16)v25);
  HIDWORD(v15) &= 0xC0000000;
  LOBYTE(v16) = v16 & 0xFE;
  LODWORD(v15) = -1;
  v17 = -1;
  v18 = 0;
  CopyUniqueId(a2, v14);
  v5 = (*(__int64 (__fastcall **)(_BYTE *))(a1 + 536))(v14);
  if ( *(_BYTE *)(a1 + 544) )
    v6 = v5 & *(_DWORD *)(a1 + 548);
  else
    v6 = v5 % *(_DWORD *)(a1 + 504);
  v7 = 0;
  v8 = *(_QWORD *)(a1 + 512);
  v9 = *(_DWORD *)(v8 + 24LL * v6);
  v10 = v8 + 24LL * v6;
  if ( v9 > 0 )
  {
    do
    {
      if ( (*(unsigned __int8 (__fastcall **)(__int64, _BYTE *))(a1 + 528))(*(_QWORD *)(v10 + 8) + 48LL * v7, v14) )
        break;
      ++v7;
    }
    while ( v7 < v9 );
  }
  if ( v7 != v9 )
  {
    v11 = v7 | (v6 << 16);
    if ( v11 != -1 )
      return *(unsigned int *)(*(_QWORD *)(*(_QWORD *)(a1 + 512) + 24 * ((unsigned __int64)v11 >> 16) + 8)
                             + 48LL * (unsigned __int16)v11
                             + 16);
  }
  *(_DWORD *)(a1 + 356) |= 0x1000u;
  v12 = sub_14001BE10(a1 + 128);
  v21 &= 0xC0000000;
  v22 &= ~1u;
  LODWORD(v15) = -1;
  v13 = v12;
  v16 = 0;
  v20 = v12;
  v23 = v15;
  CopyUniqueId(a2, v19);
  sub_1400212C0(a1 + 504, v19);
  (*(void (__fastcall **)(__int64, _QWORD))(*(_QWORD *)a1 + 928LL))(a1, v13);
  return v13;
}

// ==== sub_140027AC0 @ 140027ac0 
void __fastcall sub_140027AC0(__int64 a1)
{
  int v2; // ebx
  __int64 v3; // r14
  __int64 v4; // rsi
  __int64 v5; // rax
  __int64 v6; // rcx

  v2 = *(_DWORD *)(a1 + 128) - 1;
  if ( v2 >= 0 )
  {
    v3 = 4LL * v2;
    v4 = v3;
    do
    {
      v5 = (*(__int64 (__fastcall **)(void *, _QWORD))(*(_QWORD *)off_14010A040 + 168LL))(
             off_14010A040,
             *(unsigned int *)(v3 + *(_QWORD *)(a1 + 136)));
      if ( !v5 || !(unsigned __int8)sub_14002AFD0(v5) )
      {
        v6 = *(int *)(a1 + 128);
        if ( (int)v6 > 0 )
        {
          if ( v2 != (_DWORD)v6 - 1 )
            *(_DWORD *)(v4 + *(_QWORD *)(a1 + 136)) = *(_DWORD *)(*(_QWORD *)(a1 + 136) + 4 * v6 - 4);
          --*(_DWORD *)(a1 + 128);
        }
      }
      v4 -= 4;
      v3 -= 4;
      --v2;
    }
    while ( v2 >= 0 );
  }
}

// ==== sub_140028BD0 @ 140028bd0 
__int64 __fastcall sub_140028BD0(__int64 a1)
{
  _QWORD *v1; // rcx
  __int64 result; // rax

  v1 = *(_QWORD **)(a1 + 72);
  for ( result = 0; v1; result = (unsigned int)(result + 1) )
    v1 = (_QWORD *)*v1;
  return result;
}

// ==== sub_140029AA0 @ 140029aa0 
_QWORD *__fastcall sub_140029AA0(__int64 a1, __int64 *a2, unsigned int a3)
{
  unsigned __int8 v6; // bl
  _QWORD *v7; // rsi
  __int64 v8; // rax
  __int64 v9; // rdx
  __int64 v11; // [rsp+30h] [rbp+8h] BYREF

  if ( (*(_BYTE *)(a1 + 94) & 1) == 0 )
    sub_140027900(off_14010A050, *(unsigned int *)(a1 + 40));
  *(_BYTE *)(a1 + 94) |= 3u;
  v6 = (*(__int64 (__fastcall **)(void *))(*(_QWORD *)off_14010A040 + 520LL))(off_14010A040);
  (*(void (__fastcall **)(void *, _QWORD))(*(_QWORD *)off_14010A040 + 512LL))(off_14010A040, 0);
  v11 = *a2;
  v7 = (_QWORD *)sub_1400403A0(a1, a3, &v11);
  *v7 = *(_QWORD *)(a1 + 72);
  *(_QWORD *)(a1 + 72) = v7;
  (*(void (__fastcall **)(void *, _QWORD))(*(_QWORD *)off_14010A040 + 512LL))(off_14010A040, v6);
  if ( (*(unsigned __int8 (__fastcall **)(void *, __int64))(*(_QWORD *)off_14010A040 + 528LL))(off_14010A040, a1) )
  {
    v8 = sub_140013940(64);
    if ( v8 )
      v9 = sub_140028730(v8, a1, v7, 0);
    else
      v9 = 0;
    (*(void (__fastcall **)(void *, __int64))(*(_QWORD *)off_14010A040 + 664LL))(off_14010A040, v9);
  }
  sub_14002B3D0(a1, 3);
  *((_DWORD *)off_14010A038 + 89) |= 0x1000u;
  sub_14002B530(a1, v7);
  return v7;
}

// ==== sub_140029CF0 @ 140029cf0 
void __fastcall sub_140029CF0(__int64 a1)
{
  *(_BYTE *)(a1 + 94) &= ~4u;
}

// ==== sub_140029D00 @ 140029d00 
void __fastcall sub_140029D00(__int64 a1)
{
  *(_BYTE *)(a1 + 94) |= 4u;
}

// ==== sub_140029E80 @ 140029e80 
_QWORD *__fastcall sub_140029E80(__int64 a1, _QWORD *a2)
{
  _QWORD *result; // rax

  result = *(_QWORD **)(a1 + 72);
  if ( !result )
    return nullptr;
  while ( *a2 != result[4] )
  {
    result = (_QWORD *)*result;
    if ( !result )
      return nullptr;
  }
  return result;
}

// ==== sub_14002A1B0 @ 14002a1b0 
void *__fastcall sub_14002A1B0(__int64 a1)
{
  _QWORD *i; // rbx
  unsigned int *v3; // rbx
  __int64 v4; // rax
  __int64 v5; // rbx
  __int64 *v6; // rax
  void *result; // rax

  for ( i = *(_QWORD **)(a1 + 72); i; i = (_QWORD *)*i )
    sub_14004BC60(i);
  v3 = (unsigned int *)(a1 + 56);
  if ( *(_DWORD *)(a1 + 56) != -1 && a1 != -56 )
  {
    do
    {
      v4 = (*(__int64 (__fastcall **)(void *, _QWORD))(*(_QWORD *)off_14010A040 + 752LL))(off_14010A040, *v3);
      if ( v4 && *(_DWORD *)(*(_QWORD *)(v4 + 16) + 88LL) != *(_DWORD *)(a1 + 88) )
        sub_14004BC60(v4);
      v3 = *((unsigned int **)v3 + 1);
    }
    while ( v3 );
  }
  v5 = (*(__int64 (__fastcall **)(void *, _QWORD))(*(_QWORD *)off_14010A040 + 168LL))(
         off_14010A040,
         *(unsigned int *)(a1 + 40));
  (*(void (__fastcall **)(__int64))(*(_QWORD *)v5 + 48LL))(v5);
  (*(void (__fastcall **)(__int64))(*(_QWORD *)v5 + 24LL))(v5);
  v6 = *(__int64 **)(a1 + 72);
  for ( *(_BYTE *)(a1 + 94) &= ~1u; v6; v6 = (__int64 *)*v6 )
    *((_DWORD *)v6 + 7) &= ~0x100u;
  *(_BYTE *)(a1 + 94) &= ~2u;
  sub_14002B3D0(a1, 3);
  result = off_14010A038;
  *((_DWORD *)off_14010A038 + 89) |= 0x1000u;
  return result;
}

// ==== sub_14002A2A0 @ 14002a2a0 
__int64 __fastcall sub_14002A2A0(__int64 a1)
{
  return *(_QWORD *)(a1 + 72);
}

// ==== sub_14002A730 @ 14002a730 
__int64 __fastcall sub_14002A730(__int64 a1)
{
  return *(unsigned int *)(a1 + 40);
}

// ==== sub_14002AFE0 @ 14002afe0 
bool __fastcall sub_14002AFE0(__int64 a1, __int64 a2)
{
  return a2 == *(_QWORD *)(a1 + 32);
}

// ==== sub_14002EA50 @ 14002ea50 
char __fastcall sub_14002EA50(__int64 a1, _DWORD *a2)
{
  __int64 v4; // rdx
  int v5; // ebx
  __int64 v7; // rcx
  _DWORD *v8; // r8
  _BYTE *v9; // rdx
  __int64 v10; // rcx
  int v11; // [rsp+50h] [rbp+8h] BYREF
  int v12; // [rsp+60h] [rbp+18h] BYREF
  __int64 v13; // [rsp+68h] [rbp+20h] BYREF

  if ( (*(_BYTE *)(a1 + 25) & 1) != 0 )
  {
    v12 = 128;
    if ( CUtlBuffer::CheckArbitraryPeekGet((CUtlBuffer *)a1, 0, &v12) )
    {
      v4 = 0;
      if ( (*(_DWORD *)(a1 + 4) & 0x7FFFFFFF) != 0 )
        v4 = *(_QWORD *)(a1 + 8);
      v13 = v4 + *(_DWORD *)(a1 + 16) - *(_DWORD *)(a1 + 36);
      v5 = v13;
      *a2 = V_StringToInt32(v13, 0, &v11, &v13, 2, 0);
      if ( (_DWORD)v13 != v5 )
      {
        *(_DWORD *)(a1 + 16) += v13 - v5;
        return v11;
      }
      return 0;
    }
LABEL_25:
    *a2 = 0;
    return 0;
  }
  if ( !CUtlBuffer::CheckGet((CUtlBuffer *)a1, 4) )
    goto LABEL_25;
  if ( (*(_BYTE *)(a1 + 56) & 1) == 0 )
  {
    if ( (*(_DWORD *)(a1 + 4) & 0x7FFFFFFF) != 0 )
      v10 = *(_QWORD *)(a1 + 8);
    else
      v10 = 0;
    v8 = (_DWORD *)(a1 + 16);
    *a2 = *(_DWORD *)(*(_DWORD *)(a1 + 16) - *(_DWORD *)(a1 + 36) + v10);
    goto LABEL_24;
  }
  if ( (*(_DWORD *)(a1 + 4) & 0x7FFFFFFF) != 0 )
    v7 = *(_QWORD *)(a1 + 8);
  else
    v7 = 0;
  v8 = (_DWORD *)(a1 + 16);
  if ( !a2 )
  {
LABEL_24:
    *v8 += 4;
    return 1;
  }
  v9 = (_BYTE *)(v7 + *(_DWORD *)(a1 + 16) - *(_DWORD *)(a1 + 36));
  if ( !v9 )
    v9 = a2;
  if ( (*(_BYTE *)(a1 + 56) & 1) != 0 )
  {
    LOBYTE(v11) = v9[3];
    BYTE1(v11) = v9[2];
    BYTE2(v11) = v9[1];
    HIBYTE(v11) = *v9;
    *a2 = v11;
    *(_DWORD *)(a1 + 16) += 4;
    return 1;
  }
  else
  {
    if ( a2 != (_DWORD *)v9 )
      *a2 = *(_DWORD *)v9;
    *(_DWORD *)(a1 + 16) += 4;
    return 1;
  }
}

// ==== sub_140030B10 @ 140030b10 
__int64 *__fastcall sub_140030B10(__int64 a1)
{
  int v2; // ecx
  const char *v4; // rdi
  const char *v5; // rax
  const char *v6; // r8

  if ( dword_140111AF0 > *(_DWORD *)(*((_QWORD *)NtCurrentTeb()->ThreadLocalStoragePointer + (unsigned int)TlsIndex)
                                   + 56LL) )
  {
    Init_thread_header(&dword_140111AF0);
    if ( dword_140111AF0 == -1 )
    {
      qword_140111AE8 = 0;
      qword_140111AE0 = 0;
      Init_thread_footer(&dword_140111AF0);
    }
  }
  v2 = *(_DWORD *)(a1 + 28) & 0x3F;
  if ( v2 == 5 )
    return *(__int64 **)(a1 + 8);
  if ( (unsigned int)(v2 - 1) <= 0xF || (unsigned int)(v2 - 33) <= 0xF )
    v4 = (const char *)(*(__int64 (__fastcall **)(__int64))(*(_QWORD *)qword_140111780[v2] + 56LL))(qword_140111780[v2]);
  else
    v4 = "unknown";
  v5 = (const char *)(*(__int64 (__fastcall **)(__int64))(*(_QWORD *)qword_1401117A8 + 56LL))(qword_1401117A8);
  v6 = (const char *)&unk_1400EB742;
  if ( *(_QWORD *)(a1 + 32) )
    v6 = *(const char **)(a1 + 32);
  Msg(" * Requested DmAttribute of value of type \"%s\" From DmAttribute \"%s\" which is type \"%s\"\n", v5, v6, v4);
  return &qword_140111AE0;
}

// ==== sub_140032480 @ 140032480 
__int64 *__fastcall sub_140032480(__int64 a1, _QWORD *a2)
{
  __int64 *result; // rax
  int v5; // ecx
  __int64 v6; // rcx
  __int64 v7; // rdi
  __int64 v8; // rcx
  char v9; // [rsp+40h] [rbp+8h] BYREF

  result = (__int64 *)(*(_DWORD *)(a1 + 28) & 0x3F);
  if ( (*(_BYTE *)(a1 + 28) & 0x3F) == 5 )
  {
    result = sub_140030B10(a1);
    if ( *result != *a2 )
    {
      result = (__int64 *)(*(_DWORD *)(a1 + 28) >> 6);
      if ( (*(_DWORD *)(a1 + 28) & 0x40) == 0 )
      {
        result = (__int64 *)(*((__int64 (__fastcall **)(__int64 (__fastcall ***)()))*off_14010A048[0] + 11))(off_14010A048[0]);
        if ( (unsigned int)result <= 2
          || (_DWORD)result == 4
          && (result = (__int64 *)(*(_DWORD *)(a1 + 28) >> 11), (*(_DWORD *)(a1 + 28) & 0x800) == 0) )
        {
          v5 = *(_DWORD *)(a1 + 28);
          if ( (v5 & 0x100) == 0 && (v5 & 0x4000) != 0 )
            sub_14002B350(*(_QWORD *)(a1 + 16), a1);
          v6 = *(_QWORD *)(a1 + 16);
          *(_DWORD *)(a1 + 28) = *(_DWORD *)(a1 + 28) & 0xFFFD7EFF | 0x8100;
          sub_14002B310(v6);
          if ( (*(unsigned __int8 (__fastcall **)(void *, _QWORD))(*(_QWORD *)off_14010A040 + 528LL))(
                 off_14010A040,
                 *(_QWORD *)(a1 + 16)) )
          {
            v7 = sub_140013940(72);
            if ( v7 )
            {
              *(_QWORD *)v7 = &CUndoElement::`vftable';
              *(_QWORD *)(v7 + 16) = 0;
              *(_QWORD *)(v7 + 24) = 0;
              *(_QWORD *)(v7 + 16) = *(_QWORD *)(*(__int64 (__fastcall **)(void *, char *, const char *))(*(_QWORD *)off_14010A040 + 672LL))(
                                                  off_14010A040,
                                                  &v9,
                                                  "CUndoAttributeSetValueElement");
              v8 = *(_QWORD *)(*(__int64 (__fastcall **)(void *, char *, const char *))(*(_QWORD *)off_14010A040 + 680LL))(
                                off_14010A040,
                                &v9,
                                "CUndoAttributeSetValueElement");
              *(_QWORD *)v7 = &CUndoAttributeSetValueElement<CUtlSymbolLarge>::`vftable';
              *(_QWORD *)(v7 + 24) = v8;
              *(_QWORD *)(v7 + 8) = "CUndoAttributeSetValueElement";
              *(_BYTE *)(v7 + 32) = 0;
              *(_QWORD *)(v7 + 40) = 0;
              *(_QWORD *)(v7 + 56) = 0;
              *(_QWORD *)(v7 + 64) = 0;
              *(_DWORD *)(v7 + 48) = sub_14002A730(*(_QWORD *)(a1 + 16));
              *(_QWORD *)(v7 + 56) = *sub_140030B10(a1);
              *(_QWORD *)(v7 + 64) = *a2;
              *(_QWORD *)(v7 + 40) = *(_QWORD *)(a1 + 32);
            }
            else
            {
              v7 = 0;
            }
            (*(void (__fastcall **)(void *, __int64))(*(_QWORD *)off_14010A040 + 664LL))(off_14010A040, v7);
          }
          **(_QWORD **)(a1 + 8) = *a2;
          return (__int64 *)sub_14004BA90(a1, 0, 0);
        }
      }
    }
  }
  return result;
}

// ==== sub_140033020 @ 140033020 
int *__fastcall sub_140033020(__int64 a1, _DWORD *a2)
{
  int *result; // rax
  __int64 v5; // rbx
  __int64 *v6; // rax
  __int64 v7; // rcx
  int v8; // ecx
  __int64 v9; // rcx
  __int64 v10; // rax
  __int64 v11; // rdx
  __int64 v12; // [rsp+30h] [rbp+8h] BYREF

  result = (int *)(*(_DWORD *)(a1 + 28) & 0x3F);
  if ( (*(_BYTE *)(a1 + 28) & 0x3F) == 1 )
  {
    result = sub_14001A310(a1);
    if ( *result != *a2 )
    {
      v5 = *(_QWORD *)(*(_QWORD *)(a1 + 8) + 8LL);
      if ( !v5
        || (v6 = (__int64 *)(*(__int64 (__fastcall **)(void *))(*(_QWORD *)off_14010A040 + 168LL))(off_14010A040)) == nullptr
        || (v7 = *v6,
            v12 = v5,
            result = (int *)(*(__int64 (__fastcall **)(__int64 *, __int64 *))(v7 + 32))(v6, &v12),
            (_BYTE)result) )
      {
        result = (int *)(*(_DWORD *)(a1 + 28) >> 6);
        if ( (*(_DWORD *)(a1 + 28) & 0x40) == 0 )
        {
          result = (int *)(*((__int64 (__fastcall **)(__int64 (__fastcall ***)()))*off_14010A048[0] + 11))(off_14010A048[0]);
          if ( (unsigned int)result <= 2
            || (_DWORD)result == 4
            && (result = (int *)(*(_DWORD *)(a1 + 28) >> 11), (*(_DWORD *)(a1 + 28) & 0x800) == 0) )
          {
            v8 = *(_DWORD *)(a1 + 28);
            if ( (v8 & 0x100) == 0 && (v8 & 0x4000) != 0 )
              sub_14002B350(*(_QWORD *)(a1 + 16), a1);
            v9 = *(_QWORD *)(a1 + 16);
            *(_DWORD *)(a1 + 28) = *(_DWORD *)(a1 + 28) & 0xFFFD7EFF | 0x8100;
            sub_14002B310(v9);
            if ( (*(unsigned __int8 (__fastcall **)(void *, _QWORD))(*(_QWORD *)off_14010A040 + 528LL))(
                   off_14010A040,
                   *(_QWORD *)(a1 + 16)) )
            {
              v10 = sub_140013940(64);
              if ( v10 )
                v11 = sub_14003B880(v10, a1, a2);
              else
                v11 = 0;
              (*(void (__fastcall **)(void *, __int64))(*(_QWORD *)off_14010A040 + 664LL))(off_14010A040, v11);
            }
            sub_14002EDD0(a1, a2);
            return (int *)sub_14004BA90(a1, 0, 0);
          }
        }
      }
    }
  }
  return result;
}

// ==== sub_140035CE0 @ 140035ce0 
_QWORD *__fastcall sub_140035CE0(_QWORD *a1)
{
  *a1 = 0;
  a1[1] = 0;
  return a1;
}

// ==== sub_14003DE60 @ 14003de60 
__int64 __fastcall sub_14003DE60(unsigned int **a1, __int64 a2)
{
  unsigned int *v3; // rdx
  __int64 v4; // rdx
  void **v6; // [rsp+20h] [rbp-28h] BYREF
  unsigned int *v7; // [rsp+28h] [rbp-20h]
  __int64 v8; // [rsp+30h] [rbp-18h]

  v3 = *a1;
  v6 = &CDmArrayAttributeOp<CUtlSymbolLarge>::`vftable';
  v7 = a1[1];
  v4 = *v3;
  v8 = *((_QWORD *)v7 + 1);
  return sub_140045460(&v6, v4, a2);
}

// ==== sub_14003E690 @ 14003e690 
const char *__fastcall sub_14003E690(int a1)
{
  if ( (unsigned int)(a1 - 1) <= 0xF || (unsigned int)(a1 - 33) <= 0xF )
    return (const char *)(*(__int64 (__fastcall **)(__int64))(*(_QWORD *)qword_140111780[a1] + 56LL))(qword_140111780[a1]);
  else
    return "unknown";
}

// ==== sub_1400409B0 @ 1400409b0 
void __fastcall sub_1400409B0(__int64 *a1, __int64 a2)
{
  __int64 v2; // rbx
  int v3; // edi
  __int64 v4; // rcx
  __int64 v5; // r8
  int v6; // eax

  v2 = *a1;
  v3 = a2;
  v4 = *(int *)(*a1 + 16);
  if ( (int)v4 < (int)a2 && (*(_DWORD *)(v2 + 20) & 0x40000000) == 0 )
  {
    v5 = 8LL * (int)a2;
    LOBYTE(a2) = (*(_DWORD *)(v2 + 20) & 0xC0000000) == 0;
    *(_QWORD *)(v2 + 8) = UtlVectorMemory_Alloc(*(_QWORD *)(v2 + 8), a2, v5, 8 * v4);
    v6 = *(_DWORD *)(v2 + 20);
    if ( (v6 & 0xC0000000) != 0 )
      *(_DWORD *)(v2 + 20) = v6 & 0x3FFFFFFF;
    *(_DWORD *)(v2 + 16) = v3;
  }
}

// ==== sub_140043DF0 @ 140043df0 
const char *__fastcall sub_140043DF0(__int64 a1)
{
  __int64 v1; // rdx

  v1 = *(_DWORD *)(a1 + 28) & 0x3F;
  if ( (unsigned int)(v1 - 1) <= 0xF || (unsigned int)(v1 - 33) <= 0xF )
    return (const char *)(*(__int64 (__fastcall **)(__int64))(*(_QWORD *)qword_140111780[v1] + 56LL))(qword_140111780[v1]);
  else
    return "unknown";
}

// ==== sub_140044420 @ 140044420 
__int64 __fastcall sub_140044420(_QWORD *a1, __int64 a2)
{
  __int64 result; // rax

  if ( a2 && (*(_BYTE *)(a2 + 28) & 0x3F) == 0x25 )
  {
    a1[1] = a2;
    result = *(_QWORD *)(a2 + 8);
    *a1 = result;
  }
  else
  {
    a1[1] = 0;
    *a1 = 0;
    return 0;
  }
  return result;
}

// ==== sub_14004B0C0 @ 14004b0c0 
bool __fastcall sub_14004B0C0(__int64 a1)
{
  if ( dword_140111AD8 > *(_DWORD *)(*((_QWORD *)NtCurrentTeb()->ThreadLocalStoragePointer + (unsigned int)TlsIndex)
                                   + 56LL) )
  {
    Init_thread_header(&dword_140111AD8);
    if ( dword_140111AD8 == -1 )
    {
      (*(void (__fastcall **)(void *, __int64 *, const char *))(*(_QWORD *)off_14010A040 + 424LL))(
        off_14010A040,
        &qword_140111AD0,
        "name");
      Init_thread_footer(&dword_140111AD8);
    }
  }
  return *(_QWORD *)(a1 + 32) == qword_140111AD0;
}

// ==== sub_14004D8E0 @ 14004d8e0 
void __fastcall sub_14004D8E0(__int64 a1, int a2)
{
  int v4; // eax
  __int64 v5; // rdx
  _DWORD *v6; // rcx
  char *v7; // r8
  __int64 v8; // rdx
  char v9; // [rsp+20h] [rbp-18h] BYREF
  int v10; // [rsp+40h] [rbp+8h]

  if ( (*(_BYTE *)(a1 + 25) & 1) != 0 )
  {
    CUtlBuffer::Printf((CUtlBuffer *)a1, "%d", a2);
  }
  else
  {
    if ( !CUtlBuffer::CheckPut((CUtlBuffer *)a1, 4) )
      return;
    v4 = *(_DWORD *)(a1 + 4);
    if ( (*(_BYTE *)(a1 + 56) & 1) != 0 )
    {
      if ( (v4 & 0x7FFFFFFF) != 0 )
        v5 = *(_QWORD *)(a1 + 8);
      else
        v5 = 0;
      v6 = (_DWORD *)(a1 + 20);
      v7 = (char *)(v5 + *(_DWORD *)(a1 + 20) - *(_DWORD *)(a1 + 36));
      if ( v7 )
      {
        if ( (*(_BYTE *)(a1 + 56) & 1) != 0 )
        {
          LOBYTE(v10) = HIBYTE(a2);
          BYTE1(v10) = BYTE2(a2);
          BYTE2(v10) = BYTE1(a2);
          HIBYTE(v10) = a2;
          *(_DWORD *)v7 = v10;
          *v6 += 4;
          CUtlBuffer::AddNullTermination((CUtlBuffer *)a1);
          return;
        }
        if ( v7 != &v9 )
        {
          *(_DWORD *)v7 = a2;
          *v6 += 4;
          CUtlBuffer::AddNullTermination((CUtlBuffer *)a1);
          return;
        }
      }
    }
    else
    {
      if ( (v4 & 0x7FFFFFFF) != 0 )
        v8 = *(_QWORD *)(a1 + 8);
      else
        v8 = 0;
      v6 = (_DWORD *)(a1 + 20);
      *(_DWORD *)(*(_DWORD *)(a1 + 20) - *(_DWORD *)(a1 + 36) + v8) = a2;
    }
    *v6 += 4;
    CUtlBuffer::AddNullTermination((CUtlBuffer *)a1);
  }
}

// ==== sub_140056930 @ 140056930 
__int64 __fastcall sub_140056930(__int64 a1)
{
  void **v2; // [rsp+20h] [rbp-28h] BYREF
  __int64 v3; // [rsp+28h] [rbp-20h]
  __int64 v4; // [rsp+30h] [rbp-18h]

  v2 = &CDmArrayAttributeOp<CUtlSymbolLarge>::`vftable';
  v3 = *(_QWORD *)(a1 + 8);
  v4 = *(_QWORD *)(v3 + 8);
  return sub_140055F10(&v2);
}

// ==== sub_140059260 @ 140059260 
__int64 __fastcall sub_140059260(__int64 a1, __int64 a2)
{
  __int64 v4; // rcx

  v4 = qword_140111780[*(_DWORD *)(a1 + 28) & 0x3F];
  return (*(__int64 (__fastcall **)(__int64, __int64, __int64))(*(_QWORD *)v4 + 104LL))(v4, a1, a2);
}

// ==== sub_1400595F0 @ 1400595f0 
__int64 __fastcall sub_1400595F0(__int64 a1)
{
  __int64 v1; // rcx

  v1 = qword_140111780[*(_DWORD *)(a1 + 28) & 0x3F];
  return (*(__int64 (__fastcall **)(__int64))(*(_QWORD *)v1 + 40LL))(v1);
}

// ==== sub_140061230 @ 140061230 
char __fastcall sub_140061230(__int64 a1, int a2)
{
  if ( a2 )
    return (*(__int64 (__fastcall **)(__int64, __int64))(*(_QWORD *)qword_140111780[a2] + 48LL))(
             qword_140111780[a2],
             a1);
  else
    return 0;
}

// ==== sub_14006A1C0 @ 14006a1c0 
__int64 __fastcall sub_14006A1C0(__int64 a1, __int64 a2)
{
  __int64 v4; // rcx

  v4 = qword_140111780[*(_DWORD *)(a1 + 28) & 0x3F];
  return (*(__int64 (__fastcall **)(__int64, __int64, __int64))(*(_QWORD *)v4 + 112LL))(v4, a1, a2);
}

// ==== sub_14006FC70 @ 14006fc70 
__int64 __fastcall sub_14006FC70(__int64 a1, __int64 a2, __int64 a3)
{
  __int64 CStringCharConversion; // rax
  __int64 v7; // r8
  unsigned int v8; // eax
  unsigned int v9; // esi
  __int64 v10; // rdi
  _QWORD *v11; // rax
  _QWORD *v12; // rax
  unsigned int v13; // ebp
  __int64 v14; // rax
  void *v15; // r8
  __int64 v16; // r14
  int v17; // eax
  int v18; // esi
  char v19; // dl
  _DWORD *v20; // rdi
  __int64 v21; // rcx
  __int64 v22; // rdi
  int v23; // eax
  __int64 v24; // rdx
  bool v25; // sf
  unsigned __int8 v26; // bl
  int i; // esi
  __int64 v28; // rcx
  __int64 v29; // rcx
  __int64 v30; // rcx
  _BYTE v32[104]; // [rsp+30h] [rbp-68h] BYREF
  char v33; // [rsp+A0h] [rbp+8h] BYREF

  CStringCharConversion = GetCStringCharConversion();
  sub_1400BA650(CStringCharConversion);
  sub_1400BA640(",");
  sub_14007A670(v32);
  LOBYTE(v7) = *(_DWORD *)(a1 + 160) == 1;
  sub_14007AB90(v32, a3, v7);
  v8 = sub_14007B860(v32);
  v9 = v8;
  if ( v8 == -1 )
  {
LABEL_48:
    sub_1400BA650(0);
    sub_1400BA640(0);
    v26 = 1;
    goto LABEL_49;
  }
  v10 = sub_14007B9E0(v32, v8);
  v11 = (_QWORD *)(*(__int64 (__fastcall **)(void *, char *, const char *))(*(_QWORD *)off_14010A040 + 424LL))(
                    off_14010A040,
                    &v33,
                    "$prefix_attribute$");
  v12 = sub_140029E80(v10, v11);
  if ( v12 && (*((_DWORD *)v12 + 7) & 0x3F) != 1 )
  {
    v13 = v9;
    goto LABEL_5;
  }
  v13 = v9;
  if ( !v12 || (v22 = sub_14001A3E0(v12)) == 0 )
  {
    while ( 1 )
    {
LABEL_5:
      v14 = sub_14007B9E0(v32, v13);
      v15 = &unk_1400EB742;
      v16 = v14;
      if ( *(_QWORD *)(v14 + 80) )
        v15 = *(void **)(v14 + 80);
      CUtlBuffer::Printf((CUtlBuffer *)a2, "\"%s\"", v15);
      CUtlBuffer::Printf((CUtlBuffer *)a2, "\n{\n");
      ++*(_DWORD *)(a2 + 28);
      v17 = sub_14007B920(v32, v16);
      if ( *(_DWORD *)(a1 + 160) == 2 && v17 <= 1 )
        goto LABEL_39;
      CUtlBuffer::PutString((CUtlBuffer *)a2, "\"id\" \"elementid\" ");
      v18 = *(_DWORD *)(a2 + 28);
      if ( v18 )
      {
        v19 = *(_BYTE *)(a2 + 25);
        v20 = (_DWORD *)(a2 + 20);
        if ( (v19 & 1) != 0 && *v20 != *(_DWORD *)(a2 + 36) )
        {
          v21 = 0;
          if ( (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 )
            v21 = *(_QWORD *)(a2 + 8);
          if ( *(_BYTE *)(*v20 - *(_DWORD *)(a2 + 36) + v21 - 1) == 10 )
          {
            v20 = (_DWORD *)(a2 + 20);
LABEL_27:
            if ( (v19 & 0x10) == 0 )
            {
              for ( i = v18 - 1; i >= 0; --i )
              {
                if ( CUtlBuffer::CheckPut((CUtlBuffer *)a2, 1) )
                {
                  v28 = 0;
                  if ( (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 )
                    v28 = *(_QWORD *)(a2 + 8);
                  *(_BYTE *)(*v20 - *(_DWORD *)(a2 + 36) + v28) = 9;
                  ++*v20;
                  CUtlBuffer::AddNullTermination((CUtlBuffer *)a2);
                }
              }
            }
            goto LABEL_34;
          }
        }
        if ( !*v20 )
          goto LABEL_27;
      }
LABEL_34:
      if ( CUtlBuffer::CheckPut((CUtlBuffer *)a2, 1) )
      {
        v29 = 0;
        if ( (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 )
          v29 = *(_QWORD *)(a2 + 8);
        *(_BYTE *)(*(_DWORD *)(a2 + 20) - *(_DWORD *)(a2 + 36) + v29) = 34;
        ++*(_DWORD *)(a2 + 20);
        CUtlBuffer::AddNullTermination((CUtlBuffer *)a2);
      }
      Serialize(a2, v16 + 8);
      CUtlBuffer::PutString((CUtlBuffer *)a2, "\"\n");
LABEL_39:
      if ( (unsigned __int8)sub_140071420(a1, a2, (unsigned int)v32, v16, 0) )
      {
        v25 = --*(_DWORD *)(a2 + 28) < 0;
        if ( v25 )
          *(_DWORD *)(a2 + 28) = 0;
        CUtlBuffer::Printf((CUtlBuffer *)a2, "}\n");
      }
      if ( CUtlBuffer::CheckPut((CUtlBuffer *)a2, 1) )
      {
        v30 = 0;
        if ( (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 )
          v30 = *(_QWORD *)(a2 + 8);
        *(_BYTE *)(*(_DWORD *)(a2 + 20) - *(_DWORD *)(a2 + 36) + v30) = 10;
        ++*(_DWORD *)(a2 + 20);
        CUtlBuffer::AddNullTermination((CUtlBuffer *)a2);
      }
      v13 = sub_14007D240(v32, v13);
      if ( v13 == -1 )
        goto LABEL_48;
    }
  }
  CUtlBuffer::Printf((CUtlBuffer *)a2, "\"%s\"", "$prefix_element$");
  CUtlBuffer::Printf((CUtlBuffer *)a2, "\n{\n");
  ++*(_DWORD *)(a2 + 28);
  v23 = sub_14007B920(v32, v22);
  if ( *(_DWORD *)(a1 + 160) != 2 || v23 > 1 )
  {
    CUtlBuffer::PutString((CUtlBuffer *)a2, "\"id\" \"elementid\" ");
    LOBYTE(v24) = 34;
    sub_140070810(a2, v24);
    Serialize(a2, v22 + 8);
    CUtlBuffer::PutString((CUtlBuffer *)a2, "\"\n");
  }
  if ( (unsigned __int8)sub_140071420(a1, a2, (unsigned int)v32, v22, 1) )
  {
    v25 = --*(_DWORD *)(a2 + 28) < 0;
    if ( v25 )
      *(_DWORD *)(a2 + 28) = 0;
    CUtlBuffer::Printf((CUtlBuffer *)a2, "}\n");
    goto LABEL_5;
  }
  v26 = 0;
LABEL_49:
  sub_140070360(v32);
  return v26;
}

// ==== sub_140070100 @ 140070100 
_QWORD *__fastcall sub_140070100(__int64 a1, __int64 a2, __int64 a3, char a4)
{
  _QWORD *v7; // rbx
  __int64 v9; // [rsp+20h] [rbp-28h] BYREF
  __int64 v10; // [rsp+28h] [rbp-20h] BYREF
  __int64 v11; // [rsp+30h] [rbp-18h] BYREF
  _QWORD v12[2]; // [rsp+38h] [rbp-10h] BYREF

  if ( !a4 && !(unsigned __int8)sub_14002A780(a1, a2, 5) )
    return nullptr;
  (*(void (__fastcall **)(void *, _QWORD *, __int64))(*(_QWORD *)off_14010A040 + 424LL))(off_14010A040, v12, a3);
  (*(void (__fastcall **)(void *, __int64 *, __int64))(*(_QWORD *)off_14010A040 + 424LL))(off_14010A040, &v9, a2);
  v10 = v9;
  v7 = sub_140029E80(a1, &v10);
  if ( !v7 )
  {
    v11 = v9;
    v7 = sub_140029AA0(a1, &v11, 5u);
    if ( !v7 )
      return nullptr;
  }
  sub_140032480((__int64)v7, v12);
  return v7;
}

// ==== sub_140070920 @ 140070920 
__int64 __fastcall sub_140070920(__int64 a1, __int64 a2, __int64 a3)
{
  int v3; // ebp
  __int64 v4; // r14
  int v7; // ebx
  unsigned int i; // edi
  _BYTE *v9; // rax
  _BYTE *v10; // rax
  _BYTE *j; // rax
  int v12; // eax
  int v13; // ebx
  __int64 v14; // rcx
  struct CUtlCharConversion *CStringCharConversion; // rax
  __int64 v16; // rcx
  void *v17; // rdx
  __int64 v18; // rcx
  int v19; // eax

  v3 = *(_DWORD *)(a2 + 32) - *(_DWORD *)(a2 + 16);
  v4 = 0;
  v7 = 0;
  for ( i = 1; v7 < v3; ++dword_14010A3C8 )
  {
    v9 = CUtlBuffer::PeekGet((CUtlBuffer *)a2, 1, v7);
    if ( v9 )
    {
      while ( 2 )
      {
        switch ( *v9 )
        {
          case 9:
          case 0xA:
          case 0xB:
          case 0xC:
          case 0xD:
          case 0x20:
            if ( *v9 == 10 )
              ++dword_14010A3C8;
            if ( ++v7 < v3 )
            {
              v9 = CUtlBuffer::PeekGet((CUtlBuffer *)a2, 1, v7);
              if ( v9 )
                continue;
            }
            break;
          default:
            goto LABEL_8;
        }
        break;
      }
    }
LABEL_8:
    v10 = CUtlBuffer::PeekGet((CUtlBuffer *)a2, 2, v7);
    if ( v7 >= v3 || !v10 || *v10 != 47 || v10[1] != 47 )
      break;
    v7 += 2;
    for ( j = CUtlBuffer::PeekGet((CUtlBuffer *)a2, 1, v7); j; j = CUtlBuffer::PeekGet((CUtlBuffer *)a2, 1, v7) )
    {
      if ( *j == 10 )
        break;
      if ( ++v7 >= v3 )
        break;
    }
  }
  CUtlBuffer::SeekGet(a2, 1, (unsigned int)v7);
  if ( *(_BYTE *)(a2 + 24) )
    return 7;
  v12 = *(_DWORD *)(a2 + 16);
  if ( v12 == *(_DWORD *)(a2 + 32) )
    return 7;
  v13 = 0;
  v14 = 0;
  if ( (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 )
    v14 = *(_QWORD *)(a2 + 8);
  switch ( *(_BYTE *)(v12 - *(_DWORD *)(a2 + 36) + v14) )
  {
    case '"':
      CStringCharConversion = (struct CUtlCharConversion *)GetCStringCharConversion();
      v13 = CUtlBuffer::PeekDelimitedStringLength((CUtlBuffer *)a2, CStringCharConversion, 0) - 1;
      if ( v13 <= 1 )
        goto LABEL_32;
      v16 = 0;
      if ( (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 )
        v16 = *(_QWORD *)(a2 + 8);
      if ( *(_BYTE *)(v13 + *(_DWORD *)(a2 + 16) - *(_DWORD *)(a2 + 36) + v16 - 1) != 34 )
      {
LABEL_32:
        sub_140070DA0(&unk_14010A1C0, "Unexpected EOF in quoted string");
        goto LABEL_33;
      }
      i = 5;
      break;
    case ',':
      v13 = 1;
      i = 4;
      break;
    case '[':
      v13 = 1;
      i = 2;
      break;
    case ']':
      v13 = 1;
      i = 3;
      break;
    case '{':
      v13 = 1;
      i = 0;
      break;
    case '}':
      v13 = 1;
      break;
    default:
LABEL_33:
      i = -1;
      break;
  }
  CUtlBuffer::EnsureCapacity((CUtlBuffer *)a3, v13);
  v17 = nullptr;
  if ( (*(_DWORD *)(a3 + 4) & 0x7FFFFFFF) != 0 )
    v17 = *(void **)(a3 + 8);
  CUtlBuffer::Get((CUtlBuffer *)a2, v17, v13);
  CUtlBuffer::SeekGet(a3, 0, 0);
  CUtlBuffer::SeekPut(a3, 0, (unsigned int)v13);
  v18 = 0;
  if ( (*(_DWORD *)(a3 + 4) & 0x7FFFFFFF) != 0 )
    v18 = *(_QWORD *)(a3 + 8);
  if ( v13 > 0 )
  {
    v19 = dword_14010A3C8;
    do
    {
      if ( *(_BYTE *)(v18 + v4) == 10 )
        dword_14010A3C8 = ++v19;
      ++v4;
    }
    while ( v4 < v13 );
  }
  return i;
}

// ==== sub_140070DA0 @ 140070da0 
__int64 sub_140070DA0(__int64 a1, __int64 a2, ...)
{
  int v3; // ebx
  _QWORD *v4; // rdi
  const char *v5; // rcx
  char v7[2048]; // [rsp+20h] [rbp-818h] BYREF
  va_list va; // [rsp+850h] [rbp+18h] BYREF

  va_start(va, a2);
  V_vsnprintf(v7, 2048, a2, (__int64 *)va);
  Warning("%s(%d) : %s\n", *(const char **)(a1 + 512), *(_DWORD *)(a1 + 520), v7);
  v3 = 0;
  if ( *(int *)(a1 + 528) > 0 )
  {
    v4 = (_QWORD *)a1;
    do
    {
      if ( *v4 )
      {
        v5 = "%s, ";
        if ( v3 >= *(_DWORD *)(a1 + 524) )
          v5 = "(*%s*), ";
        Warning(v5);
      }
      ++v3;
      ++v4;
    }
    while ( v3 < *(_DWORD *)(a1 + 528) );
  }
  return Warning("\n");
}

// ==== sub_140070E60 @ 140070e60 
char __fastcall sub_140070E60(__int64 a1, CUtlBuffer *a2, __int64 a3, __int64 a4, char a5, char a6)
{
  const char *v10; // r8
  int v11; // eax
  __int64 v12; // rdx
  char result; // al

  if ( a5 )
  {
    if ( a6 )
    {
      v10 = "$prefix_element$";
    }
    else
    {
      v10 = (const char *)&unk_1400EB742;
      if ( *(_QWORD *)(a4 + 80) )
        v10 = *(const char **)(a4 + 80);
    }
    CUtlBuffer::Printf(a2, "\"%s\"", v10);
    CUtlBuffer::Printf(a2, "\n{\n");
  }
  ++*((_DWORD *)a2 + 7);
  v11 = sub_14007B920(a3, a4);
  if ( *(_DWORD *)(a1 + 160) != 2 || v11 > 1 )
  {
    CUtlBuffer::PutString(a2, "\"id\" \"elementid\" ");
    LOBYTE(v12) = 34;
    sub_140070810(a2, v12);
    Serialize(a2, a4 + 8);
    CUtlBuffer::PutString(a2, "\"\n");
  }
  result = sub_140071420(a1, (_DWORD)a2, a3, a4, a6);
  if ( result )
  {
    if ( --*((_DWORD *)a2 + 7) < 0 )
      *((_DWORD *)a2 + 7) = 0;
    if ( a5 )
      CUtlBuffer::Printf(a2, "}\n");
    return 1;
  }
  return result;
}

// ==== sub_140070F90 @ 140070f90 
void __fastcall sub_140070F90(__int64 a1, __int64 a2, __int64 a3)
{
  _DWORD *v5; // rsi
  __int64 v6; // rbp
  _DWORD *v7; // rdi
  unsigned int i; // r15d
  int v9; // r8d
  char v10; // dl
  int v11; // eax
  __int64 v12; // rcx
  int v13; // esi
  __int64 v14; // rcx
  __int64 v15; // rcx
  bool v16; // sf
  int v17; // r8d
  char v18; // dl
  int v19; // eax
  __int64 v20; // rcx
  int v21; // esi
  __int64 v22; // rcx
  __int64 v23; // rcx
  int v24; // esi
  char v25; // dl
  int v26; // eax
  __int64 v27; // rcx
  int v28; // esi
  __int64 v29; // rcx
  __int64 v30; // rcx
  __int64 v31; // rcx
  int v32; // r8d
  char v33; // dl
  int v34; // eax
  __int64 v35; // rcx
  int v36; // esi
  __int64 v37; // rcx
  int v38; // [rsp+68h] [rbp+10h]
  __int64 v39; // [rsp+78h] [rbp+20h] BYREF

  sub_14003BA40(&v39, a3);
  v38 = sub_140040320(&v39);
  CUtlBuffer::PutString((CUtlBuffer *)a2, "\n[\n");
  ++*(_DWORD *)(a2 + 28);
  v5 = (_DWORD *)(a2 + 36);
  v6 = 0;
  v7 = (_DWORD *)(a2 + 20);
  for ( i = 0; (int)i < v38; ++i )
  {
    if ( (*(_BYTE *)(a3 + 28) & 0x3F) != 0x25 )
    {
      v9 = *(_DWORD *)(a2 + 28);
      if ( v9 )
      {
        v10 = *(_BYTE *)(a2 + 25);
        if ( (v10 & 1) != 0 )
        {
          v11 = *v7 - *v5;
          if ( *v7 != *v5 )
          {
            v12 = 0;
            if ( (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 )
              v12 = *(_QWORD *)(a2 + 8);
            v7 = (_DWORD *)(a2 + 20);
            if ( *(_BYTE *)(v11 + v12 - 1) == 10 )
              goto LABEL_94;
          }
        }
        if ( !*v7 )
        {
LABEL_94:
          if ( (v10 & 0x10) == 0 )
          {
            v13 = v9 - 1;
            if ( v9 - 1 >= 0 )
            {
              do
              {
                if ( CUtlBuffer::CheckPut((CUtlBuffer *)a2, 1) )
                {
                  v14 = 0;
                  if ( (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 )
                    v14 = *(_QWORD *)(a2 + 8);
                  *(_BYTE *)(*v7 - *(_DWORD *)(a2 + 36) + v14) = 9;
                  ++*v7;
                  CUtlBuffer::AddNullTermination((CUtlBuffer *)a2);
                }
                --v13;
              }
              while ( v13 >= 0 );
              v7 = (_DWORD *)(a2 + 20);
            }
          }
        }
      }
      if ( CUtlBuffer::CheckPut((CUtlBuffer *)a2, 1) )
      {
        v15 = 0;
        if ( (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 )
          v15 = *(_QWORD *)(a2 + 8);
        *(_BYTE *)(*v7 - *(_DWORD *)(a2 + 36) + v15) = 34;
        ++*v7;
        CUtlBuffer::AddNullTermination((CUtlBuffer *)a2);
      }
      ++*(_DWORD *)(a2 + 28);
      v5 = (_DWORD *)(a2 + 36);
      v7 = (_DWORD *)(a2 + 20);
    }
    sub_1400595C0(v39, i, a2);
    if ( (*(_BYTE *)(a3 + 28) & 0x3F) == 0x25 )
      goto LABEL_45;
    v16 = --*(_DWORD *)(a2 + 28) < 0;
    v17 = *(_DWORD *)(a2 + 28);
    if ( v16 )
    {
      *(_DWORD *)(a2 + 28) = 0;
    }
    else
    {
      if ( !v17 )
        goto LABEL_41;
      v18 = *(_BYTE *)(a2 + 25);
      if ( (v18 & 1) == 0 )
        goto LABEL_95;
      v19 = *v7 - *v5;
      if ( *v7 == *v5 )
        goto LABEL_95;
      v20 = 0;
      if ( (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 )
        v20 = *(_QWORD *)(a2 + 8);
      v7 = (_DWORD *)(a2 + 20);
      if ( *(_BYTE *)(v19 + v20 - 1) != 10 )
      {
LABEL_95:
        if ( *v7 )
          goto LABEL_41;
      }
      if ( (v18 & 0x10) != 0 )
        goto LABEL_41;
      v21 = v17 - 1;
      if ( v17 - 1 < 0 )
        goto LABEL_41;
      do
      {
        if ( CUtlBuffer::CheckPut((CUtlBuffer *)a2, 1) )
        {
          v22 = 0;
          if ( (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 )
            v22 = *(_QWORD *)(a2 + 8);
          *(_BYTE *)(*v7 - *(_DWORD *)(a2 + 36) + v22) = 9;
          ++*v7;
          CUtlBuffer::AddNullTermination((CUtlBuffer *)a2);
        }
        --v21;
      }
      while ( v21 >= 0 );
    }
    v7 = (_DWORD *)(a2 + 20);
LABEL_41:
    if ( CUtlBuffer::CheckPut((CUtlBuffer *)a2, 1) )
    {
      v23 = 0;
      if ( (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 )
        v23 = *(_QWORD *)(a2 + 8);
      *(_BYTE *)(*v7 - *(_DWORD *)(a2 + 36) + v23) = 34;
      ++*v7;
      CUtlBuffer::AddNullTermination((CUtlBuffer *)a2);
      v7 = (_DWORD *)(a2 + 20);
    }
LABEL_45:
    if ( i != v38 - 1 )
    {
      v24 = *(_DWORD *)(a2 + 28);
      if ( v24 )
      {
        v25 = *(_BYTE *)(a2 + 25);
        if ( (v25 & 1) != 0 )
        {
          v26 = *v7 - *(_DWORD *)(a2 + 36);
          if ( *v7 != *(_DWORD *)(a2 + 36) )
          {
            v27 = 0;
            if ( (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 )
              v27 = *(_QWORD *)(a2 + 8);
            v7 = (_DWORD *)(a2 + 20);
            if ( *(_BYTE *)(v26 + v27 - 1) == 10 )
              goto LABEL_96;
          }
        }
        if ( !*v7 )
        {
LABEL_96:
          if ( (v25 & 0x10) == 0 )
          {
            v28 = v24 - 1;
            if ( v28 >= 0 )
            {
              do
              {
                if ( CUtlBuffer::CheckPut((CUtlBuffer *)a2, 1) )
                {
                  v29 = 0;
                  if ( (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 )
                    v29 = *(_QWORD *)(a2 + 8);
                  *(_BYTE *)(*v7 - *(_DWORD *)(a2 + 36) + v29) = 9;
                  ++*v7;
                  CUtlBuffer::AddNullTermination((CUtlBuffer *)a2);
                }
                --v28;
              }
              while ( v28 >= 0 );
              v7 = (_DWORD *)(a2 + 20);
            }
          }
        }
      }
      if ( CUtlBuffer::CheckPut((CUtlBuffer *)a2, 1) )
      {
        v30 = 0;
        if ( (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 )
          v30 = *(_QWORD *)(a2 + 8);
        *(_BYTE *)(*v7 - *(_DWORD *)(a2 + 36) + v30) = 44;
        ++*v7;
        CUtlBuffer::AddNullTermination((CUtlBuffer *)a2);
      }
    }
    if ( CUtlBuffer::CheckPut((CUtlBuffer *)a2, 1) )
    {
      v31 = 0;
      if ( (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 )
        v31 = *(_QWORD *)(a2 + 8);
      v5 = (_DWORD *)(a2 + 36);
      *(_BYTE *)(*v7 - *(_DWORD *)(a2 + 36) + v31) = 10;
      ++*v7;
      CUtlBuffer::AddNullTermination((CUtlBuffer *)a2);
    }
    else
    {
      v5 = (_DWORD *)(a2 + 36);
      v7 = (_DWORD *)(a2 + 20);
    }
  }
  v16 = --*(_DWORD *)(a2 + 28) < 0;
  v32 = *(_DWORD *)(a2 + 28);
  if ( v16 )
  {
    *(_DWORD *)(a2 + 28) = 0;
  }
  else if ( v32 )
  {
    v33 = *(_BYTE *)(a2 + 25);
    if ( (v33 & 1) != 0 )
    {
      v34 = *v7 - *v5;
      if ( *v7 != *v5 )
      {
        v35 = 0;
        if ( (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 )
          v35 = *(_QWORD *)(a2 + 8);
        v7 = (_DWORD *)(a2 + 20);
        if ( *(_BYTE *)(v34 + v35 - 1) == 10 )
          goto LABEL_97;
      }
    }
    if ( !*v7 )
    {
LABEL_97:
      if ( (v33 & 0x10) == 0 )
      {
        v36 = v32 - 1;
        if ( v32 - 1 >= 0 )
        {
          do
          {
            if ( CUtlBuffer::CheckPut((CUtlBuffer *)a2, 1) )
            {
              v37 = 0;
              if ( (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 )
                v37 = *(_QWORD *)(a2 + 8);
              *(_BYTE *)(*v7 - *(_DWORD *)(a2 + 36) + v37) = 9;
              ++*v7;
              CUtlBuffer::AddNullTermination((CUtlBuffer *)a2);
            }
            --v36;
          }
          while ( v36 >= 0 );
          v7 = (_DWORD *)(a2 + 20);
        }
      }
    }
  }
  if ( CUtlBuffer::CheckPut((CUtlBuffer *)a2, 1) )
  {
    if ( (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 )
      v6 = *(_QWORD *)(a2 + 8);
    *(_BYTE *)(*v7 - *(_DWORD *)(a2 + 36) + v6) = 93;
    ++*v7;
    CUtlBuffer::AddNullTermination((CUtlBuffer *)a2);
  }
}

// ==== sub_140071420 @ 140071420 HIT
char __fastcall sub_140071420(__int64 a1, __int64 a2, __int64 a3, __int64 a4, char a5)
{
  __int64 v5; // r13
  unsigned __int64 v8; // rdx
  __int64 v9; // rax
  void *v10; // rsp
  int v11; // r15d
  __int64 *v12; // r14
  const char *v13; // rsi
  __int64 v14; // rdi
  int v15; // ecx
  _BYTE *v16; // rdx
  __int64 *v17; // rax
  __int64 v18; // rax
  void *v19; // rsi
  const char *v20; // rcx
  int v21; // eax
  __int64 v22; // r15
  __int64 v23; // r14
  unsigned int v24; // edi
  const char *v25; // rax
  void *v26; // rdx
  __int64 v28; // rcx
  int v29; // esi
  char v30; // dl
  _DWORD *v31; // rdi
  __int64 v32; // rcx
  int i; // esi
  __int64 v34; // rcx
  __int64 v35; // rcx
  _DWORD *v36; // rdi
  bool v37; // sf
  int v38; // esi
  char v39; // dl
  int v40; // eax
  __int64 v41; // rcx
  int v42; // esi
  __int64 v43; // rcx
  __int64 v44; // rcx
  __int64 v45; // rcx
  _QWORD v46[6]; // [rsp+30h] [rbp+10h] BYREF

  v5 = a1;
  v8 = (8LL * (int)sub_140028BD0(a4) + 31) & 0xFFFFFFFFFFFFFFF0uLL;
  v9 = v8 + 15;
  if ( v8 + 15 < v8 )
    v9 = 0xFFFFFFFFFFFFFF0LL;
  v10 = alloca(v9 & 0xFFFFFFFFFFFFFFF0uLL);
  v11 = 0;
  v12 = v46;
  v13 = (const char *)&unk_1400EB742;
  v14 = sub_14002A2A0(a4);
  if ( !v14 )
  {
LABEL_23:
    v21 = v11 - 1;
    v22 = v11 - 1;
    if ( v21 < 0 )
      return 1;
    while ( 1 )
    {
      v23 = v46[v22];
      if ( *(_QWORD *)(v23 + 32) )
        v13 = *(const char **)(v23 + 32);
      v24 = *(_DWORD *)(v23 + 28) & 0x3F;
      if ( v24 == 1 )
      {
        CUtlBuffer::Printf((CUtlBuffer *)a2, "\"%s\" ", v13);
        sub_140071D90(v5, a2, a3, v23);
      }
      else
      {
        v25 = (const char *)(*(__int64 (__fastcall **)(void *, _QWORD))(*(_QWORD *)off_14010A040 + 200LL))(
                              off_14010A040,
                              v24);
        CUtlBuffer::Printf((CUtlBuffer *)a2, "\"%s\" \"%s\" ", v13, v25);
        if ( v24 == 5 )
        {
          sub_140059260(v23, a2);
        }
        else if ( v24 == 33 )
        {
          sub_140071900(v5, a2, a3, v23);
        }
        else
        {
          if ( v24 < 0x21 )
          {
            if ( (unsigned __int8)sub_1400595F0(v23) && CUtlBuffer::CheckPut((CUtlBuffer *)a2, 1) )
            {
              if ( (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 )
                v28 = *(_QWORD *)(a2 + 8);
              else
                v28 = 0;
              *(_BYTE *)(*(_DWORD *)(a2 + 20) - *(_DWORD *)(a2 + 36) + v28) = 10;
              ++*(_DWORD *)(a2 + 20);
              CUtlBuffer::AddNullTermination((CUtlBuffer *)a2);
            }
            v29 = *(_DWORD *)(a2 + 28);
            if ( v29 )
            {
              v30 = *(_BYTE *)(a2 + 25);
              v31 = (_DWORD *)(a2 + 20);
              if ( (v30 & 1) != 0 && *v31 != *(_DWORD *)(a2 + 36) )
              {
                v32 = (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 ? *(_QWORD *)(a2 + 8) : 0LL;
                if ( *(_BYTE *)(*v31 - *(_DWORD *)(a2 + 36) + v32 - 1) == 10 )
                {
                  v31 = (_DWORD *)(a2 + 20);
                  goto LABEL_49;
                }
              }
              if ( !*v31 )
              {
LABEL_49:
                if ( (v30 & 0x10) == 0 )
                {
                  for ( i = v29 - 1; i >= 0; --i )
                  {
                    if ( CUtlBuffer::CheckPut((CUtlBuffer *)a2, 1) )
                    {
                      if ( (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 )
                        v34 = *(_QWORD *)(a2 + 8);
                      else
                        v34 = 0;
                      *(_BYTE *)(*v31 - *(_DWORD *)(a2 + 36) + v34) = 9;
                      ++*v31;
                      CUtlBuffer::AddNullTermination((CUtlBuffer *)a2);
                    }
                  }
                }
              }
            }
            if ( CUtlBuffer::CheckPut((CUtlBuffer *)a2, 1) )
            {
              if ( (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 )
                v35 = *(_QWORD *)(a2 + 8);
              else
                v35 = 0;
              v36 = (_DWORD *)(a2 + 20);
              *(_BYTE *)(*(_DWORD *)(a2 + 20) - *(_DWORD *)(a2 + 36) + v35) = 34;
              ++*(_DWORD *)(a2 + 20);
              CUtlBuffer::AddNullTermination((CUtlBuffer *)a2);
            }
            else
            {
              v36 = (_DWORD *)(a2 + 20);
            }
            ++*(_DWORD *)(a2 + 28);
            sub_140059260(v23, a2);
            v37 = --*(_DWORD *)(a2 + 28) < 0;
            v38 = *(_DWORD *)(a2 + 28);
            if ( v37 )
            {
              *(_DWORD *)(a2 + 28) = 0;
            }
            else if ( v38 )
            {
              if ( (v39 = *(_BYTE *)(a2 + 25), (v39 & 1) != 0)
                && (v40 = *v36 - *(_DWORD *)(a2 + 36), *v36 != *(_DWORD *)(a2 + 36))
                && ((*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 ? (v41 = *(_QWORD *)(a2 + 8)) : (v41 = 0),
                    v36 = (_DWORD *)(a2 + 20),
                    *(_BYTE *)(v40 + v41 - 1) == 10)
                || !*v36 )
              {
                if ( (v39 & 0x10) == 0 )
                {
                  v42 = v38 - 1;
                  if ( v42 >= 0 )
                  {
                    do
                    {
                      if ( CUtlBuffer::CheckPut((CUtlBuffer *)a2, 1) )
                      {
                        if ( (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 )
                          v43 = *(_QWORD *)(a2 + 8);
                        else
                          v43 = 0;
                        *(_BYTE *)(*v36 - *(_DWORD *)(a2 + 36) + v43) = 9;
                        ++*v36;
                        CUtlBuffer::AddNullTermination((CUtlBuffer *)a2);
                      }
                      --v42;
                    }
                    while ( v42 >= 0 );
                    v36 = (_DWORD *)(a2 + 20);
                  }
                }
              }
            }
            if ( CUtlBuffer::CheckPut((CUtlBuffer *)a2, 1) )
            {
              if ( (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 )
                v44 = *(_QWORD *)(a2 + 8);
              else
                v44 = 0;
              *(_BYTE *)(*v36 - *(_DWORD *)(a2 + 36) + v44) = 34;
              ++*v36;
              CUtlBuffer::AddNullTermination((CUtlBuffer *)a2);
            }
            goto LABEL_90;
          }
          sub_140070F90(v5, a2, v23);
        }
      }
LABEL_90:
      if ( CUtlBuffer::CheckPut((CUtlBuffer *)a2, 1) )
      {
        if ( (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 )
          v45 = *(_QWORD *)(a2 + 8);
        else
          v45 = 0;
        *(_BYTE *)(*(_DWORD *)(a2 + 20) - *(_DWORD *)(a2 + 36) + v45) = 10;
        ++*(_DWORD *)(a2 + 20);
        CUtlBuffer::AddNullTermination((CUtlBuffer *)a2);
      }
      --v22;
      v13 = (const char *)&unk_1400EB742;
      if ( v22 < 0 )
        return 1;
    }
  }
  while ( 1 )
  {
    v15 = *(_DWORD *)(v14 + 28);
    if ( (v15 & 0x80) != 0 || (v15 & 0x20000) != 0 )
      goto LABEL_21;
    if ( sub_14002AFE0(a4, v14) )
    {
      if ( (*(_BYTE *)(v14 + 28) & 0x3F) == 5 )
      {
        v17 = sub_140030B10(v14);
        v16 = &unk_1400EB742;
        if ( *v17 )
          v16 = (_BYTE *)*v17;
      }
      else
      {
        v16 = nullptr;
      }
      v18 = -1;
      do
        ++v18;
      while ( v16[v18] );
      if ( !(_DWORD)v18 )
        goto LABEL_21;
    }
    v19 = *(void **)(v14 + 32);
    v20 = (const char *)&unk_1400EB742;
    if ( v19 )
      v20 = *(const char **)(v14 + 32);
    if ( strcmp(v20, "$prefix_attribute$") )
      break;
LABEL_20:
    v13 = (const char *)&unk_1400EB742;
LABEL_21:
    v14 = *(_QWORD *)v14;
    if ( !v14 )
    {
      v5 = a1;
      goto LABEL_23;
    }
  }
  if ( !a5 || (((*(_DWORD *)(v14 + 28) & 0x3F) - 1) & 0xFFFFFFDF) != 0 )
  {
    ++v11;
    *v12++ = v14;
    goto LABEL_20;
  }
  v26 = &unk_1400EB742;
  if ( v19 )
    v26 = v19;
  Warning("Prefix element cannot contain element or element_array attributes. ('%s')", v26);
  return 0;
}

// ==== sub_140071900 @ 140071900 
void __fastcall sub_140071900(__int64 a1, __int64 a2, __int64 a3, __int64 a4)
{
  __int64 v5; // rsi
  __int64 v8; // rbp
  int *v9; // rax
  int v10; // ecx
  __int64 v11; // r15
  int v12; // r14d
  int v13; // r13d
  __int64 v14; // rax
  __int64 v15; // rdi
  unsigned __int8 (__fastcall *v16)(__int64, __int64 *); // r8
  void *v17; // r8
  int v18; // esi
  char v19; // dl
  _DWORD *v20; // rdi
  __int64 v21; // rcx
  int i; // esi
  __int64 v23; // rcx
  const char *v24; // rax
  int v25; // esi
  char v26; // dl
  _DWORD *v27; // rdi
  __int64 v28; // rcx
  int j; // esi
  __int64 v30; // rcx
  __int64 v31; // rcx
  int v32; // esi
  char v33; // dl
  _DWORD *v34; // rdi
  __int64 v35; // rcx
  int k; // esi
  __int64 v37; // rcx
  __int64 v38; // rcx
  __int64 v39; // rcx
  int *v41; // [rsp+30h] [rbp-48h] BYREF
  __int64 v42; // [rsp+38h] [rbp-40h]
  __int64 v44; // [rsp+88h] [rbp+10h] BYREF

  v5 = a1;
  sub_140035CE0(&v41);
  v8 = 0;
  if ( a4 && (*(_BYTE *)(a4 + 28) & 0x3F) == 0x21 )
  {
    v42 = a4;
    v41 = *(int **)(a4 + 8);
  }
  else
  {
    v42 = 0;
    v41 = nullptr;
  }
  CUtlBuffer::Printf((CUtlBuffer *)a2, "\n[\n");
  ++*(_DWORD *)(a2 + 28);
  v9 = v41;
  if ( v42 )
    v10 = *v41;
  else
    v10 = 0;
  v11 = v10;
  v12 = 0;
  if ( v10 > 0 )
  {
    v13 = v10 - 1;
    while ( 1 )
    {
      v14 = (*(__int64 (__fastcall **)(void *, _QWORD))(*(_QWORD *)off_14010A040 + 168LL))(
              off_14010A040,
              *(unsigned int *)(*((_QWORD *)v9 + 1) + 4 * v8));
      v15 = v14;
      if ( !v14
        || (v16 = *(unsigned __int8 (__fastcall **)(__int64, __int64 *))(*(_QWORD *)v14 + 32LL),
            v44 = qword_140111670,
            !v16(v14, &v44)) )
      {
        v15 = 0;
      }
      if ( (unsigned __int8)sub_14007E300(a3, v15) )
      {
        v17 = &unk_1400EB742;
        if ( *(_QWORD *)(v15 + 80) )
          v17 = *(void **)(v15 + 80);
        CUtlBuffer::Printf((CUtlBuffer *)a2, "\"%s\"", v17);
        CUtlBuffer::Printf((CUtlBuffer *)a2, "\n{\n");
        sub_140070E60(v5, (CUtlBuffer *)a2, a3, v15, 0, 0);
        v18 = *(_DWORD *)(a2 + 28);
        if ( v18 )
        {
          v19 = *(_BYTE *)(a2 + 25);
          v20 = (_DWORD *)(a2 + 20);
          if ( (v19 & 1) != 0 && *v20 != *(_DWORD *)(a2 + 36) )
          {
            v21 = (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 ? *(_QWORD *)(a2 + 8) : 0LL;
            if ( *(_BYTE *)(*v20 - *(_DWORD *)(a2 + 36) + v21 - 1) == 10 )
            {
              v20 = (_DWORD *)(a2 + 20);
              goto LABEL_25;
            }
          }
          if ( !*v20 )
          {
LABEL_25:
            if ( (v19 & 0x10) == 0 )
            {
              for ( i = v18 - 1; i >= 0; --i )
              {
                if ( CUtlBuffer::CheckPut((CUtlBuffer *)a2, 1) )
                {
                  if ( (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 )
                    v23 = *(_QWORD *)(a2 + 8);
                  else
                    v23 = 0;
                  *(_BYTE *)(*v20 - *(_DWORD *)(a2 + 36) + v23) = 9;
                  ++*v20;
                  CUtlBuffer::AddNullTermination((CUtlBuffer *)a2);
                }
              }
            }
          }
        }
        if ( !CUtlBuffer::CheckPut((CUtlBuffer *)a2, 1) )
          goto LABEL_62;
        if ( (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 )
          *(_BYTE *)(*(_DWORD *)(a2 + 20) - *(_DWORD *)(a2 + 36) + *(_QWORD *)(a2 + 8)) = 125;
        else
          *(_BYTE *)(*(_DWORD *)(a2 + 20) - *(_DWORD *)(a2 + 36)) = 125;
        goto LABEL_61;
      }
      v24 = sub_14003E690(1);
      CUtlBuffer::Printf((CUtlBuffer *)a2, "\"%s\" \"", v24);
      if ( v15 )
        Serialize(a2, v15 + 8);
      v25 = *(_DWORD *)(a2 + 28);
      if ( v25 )
      {
        v26 = *(_BYTE *)(a2 + 25);
        v27 = (_DWORD *)(a2 + 20);
        if ( (v26 & 1) != 0 && *v27 != *(_DWORD *)(a2 + 36) )
        {
          v28 = (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 ? *(_QWORD *)(a2 + 8) : 0LL;
          if ( *(_BYTE *)(*v27 - *(_DWORD *)(a2 + 36) + v28 - 1) == 10 )
          {
            v27 = (_DWORD *)(a2 + 20);
LABEL_48:
            if ( (v26 & 0x10) == 0 )
            {
              for ( j = v25 - 1; j >= 0; --j )
              {
                if ( CUtlBuffer::CheckPut((CUtlBuffer *)a2, 1) )
                {
                  if ( (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 )
                    v30 = *(_QWORD *)(a2 + 8);
                  else
                    v30 = 0;
                  *(_BYTE *)(*v27 - *(_DWORD *)(a2 + 36) + v30) = 9;
                  ++*v27;
                  CUtlBuffer::AddNullTermination((CUtlBuffer *)a2);
                }
              }
            }
            goto LABEL_56;
          }
        }
        if ( !*v27 )
          goto LABEL_48;
      }
LABEL_56:
      if ( !CUtlBuffer::CheckPut((CUtlBuffer *)a2, 1) )
        goto LABEL_62;
      if ( (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 )
        v31 = *(_QWORD *)(a2 + 8);
      else
        v31 = 0;
      *(_BYTE *)(*(_DWORD *)(a2 + 20) - *(_DWORD *)(a2 + 36) + v31) = 34;
LABEL_61:
      ++*(_DWORD *)(a2 + 20);
      CUtlBuffer::AddNullTermination((CUtlBuffer *)a2);
LABEL_62:
      if ( v12 == v13 )
        goto LABEL_85;
      v32 = *(_DWORD *)(a2 + 28);
      if ( v32 )
      {
        v33 = *(_BYTE *)(a2 + 25);
        v34 = (_DWORD *)(a2 + 20);
        if ( (v33 & 1) != 0 && *v34 != *(_DWORD *)(a2 + 36) )
        {
          v35 = (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 ? *(_QWORD *)(a2 + 8) : 0LL;
          if ( *(_BYTE *)(*v34 - *(_DWORD *)(a2 + 36) + v35 - 1) == 10 )
          {
            v34 = (_DWORD *)(a2 + 20);
LABEL_72:
            if ( (v33 & 0x10) == 0 )
            {
              for ( k = v32 - 1; k >= 0; --k )
              {
                if ( CUtlBuffer::CheckPut((CUtlBuffer *)a2, 1) )
                {
                  if ( (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 )
                    v37 = *(_QWORD *)(a2 + 8);
                  else
                    v37 = 0;
                  *(_BYTE *)(*v34 - *(_DWORD *)(a2 + 36) + v37) = 9;
                  ++*v34;
                  CUtlBuffer::AddNullTermination((CUtlBuffer *)a2);
                }
              }
            }
            goto LABEL_80;
          }
        }
        if ( !*v34 )
          goto LABEL_72;
      }
LABEL_80:
      if ( CUtlBuffer::CheckPut((CUtlBuffer *)a2, 1) )
      {
        if ( (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 )
          v38 = *(_QWORD *)(a2 + 8);
        else
          v38 = 0;
        *(_BYTE *)(*(_DWORD *)(a2 + 20) - *(_DWORD *)(a2 + 36) + v38) = 44;
        ++*(_DWORD *)(a2 + 20);
        CUtlBuffer::AddNullTermination((CUtlBuffer *)a2);
      }
LABEL_85:
      if ( CUtlBuffer::CheckPut((CUtlBuffer *)a2, 1) )
      {
        if ( (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 )
          v39 = *(_QWORD *)(a2 + 8);
        else
          v39 = 0;
        *(_BYTE *)(*(_DWORD *)(a2 + 20) - *(_DWORD *)(a2 + 36) + v39) = 10;
        ++*(_DWORD *)(a2 + 20);
        CUtlBuffer::AddNullTermination((CUtlBuffer *)a2);
      }
      ++v12;
      if ( ++v8 >= v11 )
        break;
      v9 = v41;
      v5 = a1;
    }
  }
  if ( --*(_DWORD *)(a2 + 28) < 0 )
    *(_DWORD *)(a2 + 28) = 0;
  CUtlBuffer::Printf((CUtlBuffer *)a2, "]");
}

// ==== sub_140071D90 @ 140071d90 
void __fastcall sub_140071D90(__int64 a1, __int64 a2, __int64 a3, __int64 a4)
{
  __int64 v7; // rdi
  const char *v8; // r8
  const char *v9; // rax
  int v10; // esi
  __int64 v11; // rbp
  char v12; // dl
  _DWORD *v13; // rdi
  __int64 v14; // rcx
  int i; // esi
  __int64 v16; // rcx

  v7 = sub_14001A3E0(a4);
  if ( (unsigned __int8)sub_14007E300(a3, v7) )
  {
    v8 = (const char *)&unk_1400EB742;
    if ( *(_QWORD *)(v7 + 80) )
      v8 = *(const char **)(v7 + 80);
    CUtlBuffer::Printf((CUtlBuffer *)a2, "\"%s\"", v8);
    CUtlBuffer::Printf((CUtlBuffer *)a2, "\n{\n");
    sub_140070E60(a1, (CUtlBuffer *)a2, a3, v7, 0, 0);
    CUtlBuffer::Printf((CUtlBuffer *)a2, "}\n");
    return;
  }
  v9 = (const char *)(*(__int64 (__fastcall **)(void *, __int64))(*(_QWORD *)off_14010A040 + 200LL))(off_14010A040, 1);
  CUtlBuffer::Printf((CUtlBuffer *)a2, "\"%s\" \"", v9);
  if ( v7 )
    Serialize(a2, v7 + 8);
  v10 = *(_DWORD *)(a2 + 28);
  v11 = 0;
  if ( v10 )
  {
    v12 = *(_BYTE *)(a2 + 25);
    v13 = (_DWORD *)(a2 + 20);
    if ( (v12 & 1) != 0 && *v13 != *(_DWORD *)(a2 + 36) )
    {
      v14 = 0;
      if ( (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 )
        v14 = *(_QWORD *)(a2 + 8);
      if ( *(_BYTE *)(*v13 - *(_DWORD *)(a2 + 36) + v14 - 1) == 10 )
      {
        v13 = (_DWORD *)(a2 + 20);
LABEL_15:
        if ( (v12 & 0x10) == 0 )
        {
          for ( i = v10 - 1; i >= 0; --i )
          {
            if ( CUtlBuffer::CheckPut((CUtlBuffer *)a2, 1) )
            {
              v16 = 0;
              if ( (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 )
                v16 = *(_QWORD *)(a2 + 8);
              *(_BYTE *)(*v13 - *(_DWORD *)(a2 + 36) + v16) = 9;
              ++*v13;
              CUtlBuffer::AddNullTermination((CUtlBuffer *)a2);
            }
          }
        }
        goto LABEL_22;
      }
    }
    if ( !*v13 )
      goto LABEL_15;
  }
LABEL_22:
  if ( CUtlBuffer::CheckPut((CUtlBuffer *)a2, 1) )
  {
    if ( (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 )
      v11 = *(_QWORD *)(a2 + 8);
    *(_BYTE *)(*(_DWORD *)(a2 + 20) - *(_DWORD *)(a2 + 36) + v11) = 34;
    ++*(_DWORD *)(a2 + 20);
    CUtlBuffer::AddNullTermination((CUtlBuffer *)a2);
  }
}

// ==== sub_140071F40 @ 140071f40 
char __fastcall sub_140071F40(__int64 a1, __int64 a2, unsigned int a3, const char *a4, unsigned int a5)
{
  __int64 v8; // rbp
  _QWORD *v9; // rax
  __int64 v10; // r9
  unsigned int v11; // ebx
  _QWORD *v12; // rbp
  const char *v13; // rax
  char v15; // bl
  int v16; // ebx
  int v17; // eax
  __int64 v18; // [rsp+20h] [rbp-68h] BYREF
  __int64 v19; // [rsp+28h] [rbp-60h] BYREF
  int v20; // [rsp+30h] [rbp-58h] BYREF
  int v21; // [rsp+34h] [rbp-54h]
  __int64 v22; // [rsp+38h] [rbp-50h]
  __int64 v23; // [rsp+90h] [rbp+8h] BYREF

  v8 = sub_14007B8F0(a1 + 8, a3);
  (*(void (__fastcall **)(void *, __int64 *, const char *))(*(_QWORD *)off_14010A040 + 424LL))(off_14010A040, &v23, a4);
  v18 = v23;
  v9 = sub_140029E80(v8, &v18);
  v11 = a5;
  if ( v9 )
  {
    v12 = nullptr;
    if ( (*((_DWORD *)v9 + 7) & 0x3F) == a5 )
      v12 = v9;
  }
  else
  {
    v19 = v23;
    v12 = sub_140029AA0(v8, &v19, a5);
  }
  if ( v12 )
  {
    LOBYTE(v10) = 1;
    CUtlBuffer::CUtlBuffer(&v20, 0, 0, v10);
    if ( (unsigned int)sub_140070920(a1, a2, (__int64)&v20) == 2 )
    {
      v16 = 0;
      if ( *(_BYTE *)(a2 + 24) )
      {
LABEL_19:
        v15 = 1;
      }
      else
      {
        while ( 1 )
        {
          v17 = sub_140070920(a1, a2, (__int64)&v20);
          if ( ((v17 + 1) & 0xFFFFFFF7) == 0 )
            break;
          if ( v17 == 3 )
            goto LABEL_19;
          if ( v16 > 0 )
          {
            if ( v17 != 4 )
            {
              sub_140070DA0((__int64)&unk_14010A1C0, (__int64)"Expecting ',', didn't find it!");
              v15 = 0;
              goto LABEL_20;
            }
            v17 = sub_140070920(a1, a2, (__int64)&v20);
          }
          if ( v17 != 5 )
          {
            sub_140070DA0((__int64)&unk_14010A1C0, (__int64)"Expecting array attribute value, didn't find it!");
            v15 = 0;
            goto LABEL_20;
          }
          if ( !(unsigned __int8)sub_1400723E0(a1, v12, &v20) )
          {
            sub_140070DA0(
              (__int64)&unk_14010A1C0,
              (__int64)"Error reading in array attribute \"%s\" element %d",
              a4,
              v16);
            v15 = 0;
            goto LABEL_20;
          }
          ++v16;
          if ( *(_BYTE *)(a2 + 24) )
            goto LABEL_19;
        }
        sub_140070DA0((__int64)&unk_14010A1C0, (__int64)"Expecting ']', didn't find it!");
        v15 = 0;
      }
    }
    else
    {
      sub_140070DA0((__int64)&unk_14010A1C0, (__int64)"Expecting '[', didn't find it!");
      v15 = 0;
    }
LABEL_20:
    v20 = 0;
    if ( (v21 & 0x7FFFFFFF) != 0 && v21 >= 0 )
      (*(void (__fastcall **)(_QWORD, __int64))(*g_pMemAlloc + 24LL))(g_pMemAlloc, v22);
    return v15;
  }
  else
  {
    v13 = (const char *)(*(__int64 (__fastcall **)(void *, _QWORD))(*(_QWORD *)off_14010A040 + 200LL))(
                          off_14010A040,
                          v11);
    sub_140070DA0(
      (__int64)&unk_14010A1C0,
      (__int64)"Attempted to read an attribute (\"%s\") of an inappropriate type %s!\n",
      a4,
      v13);
    return 0;
  }
}

// ==== sub_140072180 @ 140072180 HIT
__int64 __fastcall sub_140072180(__int64 a1, __int64 a2, unsigned int a3, const char *a4, unsigned int a5, char a6)
{
  const char *v7; // rsi
  __int64 v10; // r15
  __int64 v11; // rdi
  _QWORD *v12; // rax
  _QWORD *v13; // rdi
  const char *v14; // rax
  unsigned __int8 v15; // bl
  struct CUtlCharConversion *CStringCharConversion; // r14
  int v17; // r9d
  unsigned __int64 v18; // rcx
  __int64 v19; // rax
  void *v20; // rsp
  __int64 v22; // [rsp+20h] [rbp+0h] BYREF
  __int64 v23; // [rsp+28h] [rbp+8h] BYREF
  __int64 v24; // [rsp+30h] [rbp+10h] BYREF
  _BYTE v25[24]; // [rsp+38h] [rbp+18h] BYREF
  int v26; // [rsp+50h] [rbp+30h] BYREF
  int v27; // [rsp+54h] [rbp+34h]
  __int64 v28; // [rsp+58h] [rbp+38h]

  v7 = a4;
  LOBYTE(a4) = 1;
  CUtlBuffer::CUtlBuffer(&v26, 0, 0, a4);
  if ( (unsigned int)sub_140070920(a1, a2, (__int64)&v26) != 5 )
  {
    sub_140070DA0(
      (__int64)&unk_14010A1C0,
      (__int64)"Expecting quoted attribute value for attribute \"%s\", didn't find one!",
      v7);
LABEL_15:
    v15 = 0;
    goto LABEL_23;
  }
  v10 = a1 + 8;
  v11 = sub_14007B8F0(a1 + 8, a3);
  (*(void (__fastcall **)(void *, __int64 *, const char *))(*(_QWORD *)off_14010A040 + 424LL))(off_14010A040, &v22, v7);
  v23 = v22;
  v12 = sub_140029E80(v11, &v23);
  if ( v12 )
  {
    v13 = nullptr;
    if ( (*((_DWORD *)v12 + 7) & 0x3F) == a5 )
      v13 = v12;
  }
  else
  {
    v24 = v22;
    v13 = sub_140029AA0(v11, &v24, a5);
  }
  if ( v13 )
  {
    if ( a5 == 1 )
    {
      if ( a6 )
      {
        sub_140070DA0(
          (__int64)&unk_14010A1C0,
          (__int64)"Encountered an element attribute '%s' while reading the prefix element",
          v7);
        goto LABEL_15;
      }
      CStringCharConversion = (struct CUtlCharConversion *)GetCStringCharConversion();
      v17 = CUtlBuffer::PeekDelimitedStringLength((CUtlBuffer *)&v26, CStringCharConversion, 1);
      v18 = (v17 + 31LL) & 0xFFFFFFFFFFFFFFF0uLL;
      v19 = v18 + 15;
      if ( v18 + 15 < v18 )
        v19 = 0xFFFFFFFFFFFFFF0LL;
      v20 = alloca(v19 & 0xFFFFFFFFFFFFFFF0uLL);
      CUtlBuffer::GetDelimitedString((CUtlBuffer *)&v26, CStringCharConversion, (char *)&v24, v17);
      if ( (_BYTE)v24 )
      {
        if ( !(unsigned __int8)UniqueIdFromString(v25, &v24, 0) )
        {
          sub_140070DA0(
            (__int64)&unk_14010A1C0,
            (__int64)"Invalid format for element ID encountered for attribute \"%s\"",
            v7);
          v15 = 0;
          goto LABEL_23;
        }
        sub_14007AA30(v10, v13, v25);
      }
    }
    else if ( !(unsigned __int8)sub_1400723E0(a1, v13, &v26) )
    {
      sub_140070DA0((__int64)&unk_14010A1C0, (__int64)"Error reading attribute \"%s\"", v7);
      v15 = 0;
      goto LABEL_23;
    }
    v15 = 1;
    goto LABEL_23;
  }
  v14 = (const char *)(*(__int64 (__fastcall **)(void *, _QWORD))(*(_QWORD *)off_14010A040 + 200LL))(off_14010A040, a5);
  sub_140070DA0(
    (__int64)&unk_14010A1C0,
    (__int64)"Attempted to read an attribute (\"%s\") of an inappropriate type %s!\n",
    v7,
    v14);
  v15 = 0;
LABEL_23:
  v26 = 0;
  if ( (v27 & 0x7FFFFFFF) != 0 && v27 >= 0 )
    (*(void (__fastcall **)(_QWORD, __int64))(*g_pMemAlloc + 24LL))(g_pMemAlloc, v28);
  return v15;
}

// ==== sub_1400723E0 @ 1400723e0 
__int64 __fastcall sub_1400723E0(__int64 a1, __int64 a2, __int64 a3)
{
  char *v5; // rbx
  unsigned int v6; // r15d
  char *v7; // r14
  int v8; // ecx
  unsigned int v9; // eax
  char v10; // r12
  struct CUtlCharConversion *CStringCharConversion; // rax
  struct CUtlCharConversion *v12; // rax
  __int64 v13; // r9
  __int64 v14; // rax
  unsigned __int8 v15; // al
  unsigned __int8 v16; // bl
  char *v17; // rdx
  int v19; // [rsp+20h] [rbp-E0h] BYREF
  int v20; // [rsp+24h] [rbp-DCh]
  __int64 v21; // [rsp+28h] [rbp-D8h]
  unsigned int v22; // [rsp+60h] [rbp-A0h] BYREF
  char *v23; // [rsp+68h] [rbp-98h]
  int v24; // [rsp+70h] [rbp-90h]
  unsigned int v25; // [rsp+74h] [rbp-8Ch]
  _BYTE v26[264]; // [rsp+78h] [rbp-88h] BYREF

  v5 = nullptr;
  if ( (*(_DWORD *)(a3 + 4) & 0x7FFFFFFF) != 0 )
    v5 = *(char **)(a3 + 8);
  v6 = *(_DWORD *)(a3 + 32);
  v7 = v26;
  v24 = 256;
  v25 = 0x80000000;
  v23 = v26;
  v8 = v6 + 1;
  v22 = 0;
  if ( (int)(v6 + 1) <= 0 )
  {
    v9 = 0;
    if ( v8 < 0 )
      v9 = v6 + 1;
    v22 = v9;
  }
  else
  {
    sub_140070680(&v22, 0, (unsigned int)v8);
    v7 = v23;
  }
  if ( (((*(_DWORD *)(a2 + 28) & 0x3F) - 5) & 0xFFFFFFDF) != 0 )
  {
    v10 = 0;
    CStringCharConversion = (struct CUtlCharConversion *)GetCStringCharConversion();
    v6 = CUtlBuffer::PeekDelimitedStringLength((CUtlBuffer *)a3, CStringCharConversion, 1);
    v12 = (struct CUtlCharConversion *)GetCStringCharConversion();
    CUtlBuffer::GetDelimitedString((CUtlBuffer *)a3, v12, v7, v6 + 1);
    v5 = v7;
  }
  else
  {
    v10 = 1;
    v14 = GetCStringCharConversion();
    sub_1400BA650(v14);
  }
  LOBYTE(v13) = 9;
  CUtlBuffer::CUtlBuffer(&v19, v5, v6, v13);
  if ( (*(_BYTE *)(a2 + 28) & 0x3Fu) >= 0x21 )
    v15 = sub_14006CAF0(a2, &v19);
  else
    v15 = sub_14006A1C0(a2, (__int64)&v19);
  v16 = v15;
  if ( v10 )
    sub_1400BA650(0);
  v19 = 0;
  if ( (v20 & 0x7FFFFFFF) != 0 )
  {
    if ( v20 >= 0 )
      (*(void (__fastcall **)(_QWORD, __int64))(*g_pMemAlloc + 24LL))(g_pMemAlloc, v21);
    v21 = 0;
  }
  v17 = v23;
  v20 = 0;
  v22 = 0;
  if ( v24 >= 0 && v23 != v26 )
  {
    if ( v23 && (v25 & 0xC0000000) == 0 )
      (*(void (__fastcall **)(_QWORD, char *))(*g_pMemAlloc + 24LL))(g_pMemAlloc, v23);
    v17 = v26;
    v23 = v26;
    v24 = 256;
    v25 = v25 & 0x3FFFFFFF | 0x80000000;
  }
  if ( (v25 & 0xC0000000) == 0 && v17 )
    (*(void (__fastcall **)(_QWORD))(*g_pMemAlloc + 24LL))(g_pMemAlloc);
  return v16;
}

// ==== sub_1400725E0 @ 1400725e0 HIT
__int64 __fastcall sub_1400725E0(__int64 a1, __int64 a2, _DWORD *a3, __int64 a4, char *a5)
{
  char v8; // di
  int v9; // eax
  unsigned __int8 v10; // bl
  struct CUtlCharConversion *CStringCharConversion; // rax
  int v12; // eax
  char v13; // bl
  __int64 v14; // rdi
  char *v15; // rax
  __int64 v16; // rax
  int v18; // [rsp+30h] [rbp-148h] BYREF
  int v19; // [rsp+34h] [rbp-144h]
  __int64 v20; // [rsp+38h] [rbp-140h]
  char Str[264]; // [rsp+70h] [rbp-108h] BYREF

  *a3 = -1;
  v8 = a4;
  LOBYTE(a4) = 1;
  CUtlBuffer::CUtlBuffer(&v18, 0, 0, a4);
  v9 = sub_140070920(a1, a2, (__int64)&v18);
  switch ( v9 )
  {
    case -1:
      v10 = 0;
      break;
    case 7:
      v10 = 1;
      break;
    case 5:
      CStringCharConversion = (struct CUtlCharConversion *)GetCStringCharConversion();
      CUtlBuffer::GetDelimitedString((CUtlBuffer *)&v18, CStringCharConversion, Str, 256);
      v12 = strcmp(Str, "$prefix_element$");
      v13 = v12 == 0;
      if ( v12 || v8 )
      {
        v14 = 0;
        *a5 = v13;
        if ( *(int *)(a1 + 156) < 4 )
        {
          v15 = strchr(Str, 58);
          if ( v15 )
          {
            *v15 = 0;
            v14 = (__int64)(v15 + 1);
          }
        }
        v10 = sub_140072790(a1, a2, v13);
        if ( v14 )
        {
          v16 = sub_14007B8F0(a1 + 8, (unsigned int)*a3);
          if ( v16 )
            sub_140070100(v16, (__int64)"_linked_type_", v14, 1);
        }
      }
      else
      {
        sub_140070DA0(
          (__int64)&unk_14010A1C0,
          (__int64)"Cannot unserialize a prefix element here (type \"$prefix_element$\")");
        v10 = 0;
      }
      break;
    default:
      sub_140070DA0((__int64)&unk_14010A1C0, (__int64)"Expecting element type name, didn't find it!");
      v10 = 0;
      break;
  }
  v18 = 0;
  if ( (v19 & 0x7FFFFFFF) != 0 && v19 >= 0 )
    (*(void (__fastcall **)(_QWORD, __int64))(*g_pMemAlloc + 24LL))(g_pMemAlloc, v20);
  return v10;
}

// ==== sub_140072790 @ 140072790 HIT
char __fastcall sub_140072790(__int64 a1, __int64 a2, const char *a3, unsigned int *a4, char a5)
{
  unsigned int v9; // eax
  __int64 v11; // rbx
  unsigned int v12; // ebx
  __int64 *v13; // rax
  __int64 v14; // r9
  int v15; // ecx
  __int64 v16; // rax
  int v17; // eax
  struct CUtlCharConversion *CStringCharConversion; // r12
  char v19; // bl
  char v20; // r15
  int v21; // eax
  signed int v22; // eax
  char v23; // al
  int v24; // [rsp+30h] [rbp-D0h] BYREF
  int v25; // [rsp+34h] [rbp-CCh]
  __int64 v26; // [rsp+38h] [rbp-C8h]
  _BYTE v27[16]; // [rsp+70h] [rbp-90h] BYREF
  char v28[256]; // [rsp+80h] [rbp-80h] BYREF
  char Str1[256]; // [rsp+180h] [rbp+80h] BYREF
  char v30[288]; // [rsp+280h] [rbp+180h] BYREF
  char v31; // [rsp+3B0h] [rbp+2B0h] BYREF

  *a4 = -1;
  v9 = (*(__int64 (__fastcall **)(void *, const char *, void *, _QWORD, _QWORD))(*(_QWORD *)off_14010A040 + 144LL))(
         off_14010A040,
         a3,
         &unk_1400EB742,
         *(unsigned int *)(a1 + 168),
         0);
  if ( v9 == -1 )
  {
    sub_140070DA0((__int64)qword_14010A1C0, (__int64)"Element uses unknown element type %s\n", a3);
    return 0;
  }
  else
  {
    v11 = (*(__int64 (__fastcall **)(void *, _QWORD))(*(_QWORD *)off_14010A040 + 168LL))(off_14010A040, v9);
    sub_140029CF0(v11);
    v12 = sub_14007C5C0(a1 + 8, v11);
    if ( v12 == -1 )
    {
      return 0;
    }
    else
    {
      v13 = (__int64 *)(*(__int64 (__fastcall **)(void *, char *, const char *))(*(_QWORD *)off_14010A040 + 424LL))(
                         off_14010A040,
                         &v31,
                         a3);
      v15 = dword_14010A3CC;
      v16 = *v13;
      if ( dword_14010A3CC < 64 )
      {
        qword_14010A1C0[dword_14010A3CC] = v16;
        v15 = dword_14010A3CC;
      }
      v17 = dword_14010A3D0;
      dword_14010A3CC = v15 + 1;
      LOBYTE(v14) = 1;
      if ( dword_14010A3D0 <= v15 )
        v17 = v15;
      dword_14010A3D0 = v17;
      CUtlBuffer::CUtlBuffer(&v24, 0, 0, v14);
      CStringCharConversion = (struct CUtlCharConversion *)GetCStringCharConversion();
      if ( (unsigned int)sub_140070920(a1, a2, (__int64)&v24) )
      {
        sub_140070DA0((__int64)qword_14010A1C0, (__int64)"Expecting '{', didn't find it!");
        v19 = 0;
      }
      else if ( *(_BYTE *)(a2 + 24) )
      {
LABEL_33:
        *a4 = v12;
        v19 = 1;
      }
      else
      {
        v20 = a5;
        while ( 1 )
        {
          v21 = sub_140070920(a1, a2, (__int64)&v24);
          if ( ((v21 + 1) & 0xFFFFFFF7) == 0 )
            break;
          if ( v21 == 1 )
            goto LABEL_33;
          if ( v21 != 5 )
          {
            sub_140070DA0((__int64)qword_14010A1C0, (__int64)"Expecting attribute name, didn't find it!");
            v19 = 0;
            goto LABEL_34;
          }
          CUtlBuffer::GetDelimitedString((CUtlBuffer *)&v24, CStringCharConversion, v28, 256);
          if ( (unsigned int)sub_140070920(a1, a2, (__int64)&v24) != 5 )
            goto LABEL_41;
          CUtlBuffer::GetDelimitedString((CUtlBuffer *)&v24, CStringCharConversion, Str1, 256);
          if ( !strcmp(Str1, "elementid") )
          {
            if ( (unsigned int)sub_140070920(a1, a2, (__int64)&v24) != 5 )
            {
LABEL_41:
              sub_140070DA0(
                (__int64)qword_14010A1C0,
                (__int64)"Expecting attribute type for attribute %s, didn't find it!",
                v28);
              v19 = 0;
              goto LABEL_34;
            }
            CUtlBuffer::GetDelimitedString((CUtlBuffer *)&v24, CStringCharConversion, v30, 256);
            if ( !(unsigned int)V_stricmp_fast(v28, "id") )
            {
              if ( !(unsigned __int8)UniqueIdFromString(v27, v30, 0) )
              {
                sub_140070DA0((__int64)qword_14010A1C0, (__int64)"Encountered invalid element ID data!");
                v19 = 0;
                goto LABEL_34;
              }
              sub_14007DE50(a1 + 8, v12, v27, *(unsigned int *)(a1 + 164));
            }
          }
          else
          {
            v22 = (*(__int64 (__fastcall **)(void *, char *))(*(_QWORD *)off_14010A040 + 208LL))(off_14010A040, Str1);
            if ( v22 )
            {
              if ( v22 == 33 )
              {
                if ( v20 )
                {
                  sub_140070DA0(
                    (__int64)qword_14010A1C0,
                    (__int64)"Encountered an element array attribute '%s' while reading the prefix element",
                    v28);
                  v19 = 0;
                  goto LABEL_34;
                }
                v23 = sub_140072BB0(a1, a2, v12, v28);
              }
              else if ( v22 < 33 )
              {
                v23 = sub_140072180(a1, a2, v12, v28, v22, v20);
              }
              else
              {
                v23 = sub_140071F40(a1, a2, v12, v28, v22);
              }
            }
            else
            {
              if ( v20 )
              {
                sub_140070DA0(
                  (__int64)qword_14010A1C0,
                  (__int64)"Encountered an element attribute '%s' while reading the prefix element",
                  v28);
                v19 = 0;
                goto LABEL_34;
              }
              v23 = sub_140072FF0(a1, a2, v12, (int)v28, Str1);
            }
            if ( !v23 )
              goto LABEL_44;
          }
          if ( *(_BYTE *)(a2 + 24) )
            goto LABEL_33;
        }
        sub_140070DA0((__int64)qword_14010A1C0, (__int64)"Expecting '}', didn't find it!");
LABEL_44:
        v19 = 0;
      }
LABEL_34:
      v24 = 0;
      if ( (v25 & 0x7FFFFFFF) != 0 && v25 >= 0 )
        (*(void (__fastcall **)(_QWORD, __int64))(*g_pMemAlloc + 24LL))(g_pMemAlloc, v26);
      --dword_14010A3CC;
      return v19;
    }
  }
}

// ==== sub_140072BB0 @ 140072bb0 
char __fastcall sub_140072BB0(__int64 a1, __int64 a2, unsigned int a3, const char *a4)
{
  __int64 v7; // rdi
  _QWORD *v8; // rax
  __int64 v9; // r9
  _QWORD *v10; // r15
  struct CUtlCharConversion *v12; // rbx
  char v13; // bl
  int v14; // r13d
  int v15; // eax
  char *v16; // rbx
  char *v17; // rax
  __int64 v18; // rdi
  _QWORD *v19; // rax
  __int64 v20; // [rsp+30h] [rbp-D0h] BYREF
  __int64 v21; // [rsp+38h] [rbp-C8h] BYREF
  __int64 v22; // [rsp+40h] [rbp-C0h] BYREF
  __int64 v23; // [rsp+48h] [rbp-B8h] BYREF
  __int64 v24; // [rsp+50h] [rbp-B0h] BYREF
  __int64 v25; // [rsp+58h] [rbp-A8h] BYREF
  __int64 v26; // [rsp+60h] [rbp-A0h] BYREF
  __int64 CStringCharConversion; // [rsp+68h] [rbp-98h]
  int v28; // [rsp+70h] [rbp-90h] BYREF
  int v29; // [rsp+74h] [rbp-8Ch]
  __int64 v30; // [rsp+78h] [rbp-88h]
  char v31[16]; // [rsp+B0h] [rbp-50h] BYREF
  char Str[256]; // [rsp+C0h] [rbp-40h] BYREF
  char v33[256]; // [rsp+1C0h] [rbp+C0h] BYREF
  unsigned int v34; // [rsp+2F0h] [rbp+1F0h] BYREF

  v7 = sub_14007B8F0(a1 + 8, a3);
  (*(void (__fastcall **)(void *, __int64 *, const char *))(*(_QWORD *)off_14010A040 + 424LL))(off_14010A040, &v20, a4);
  v22 = v20;
  v8 = sub_140029E80(v7, &v22);
  if ( v8 )
  {
    v10 = nullptr;
    if ( (*((_BYTE *)v8 + 28) & 0x3F) == 0x21 )
      v10 = v8;
  }
  else
  {
    v23 = v20;
    v10 = sub_140029AA0(v7, &v23, 0x21u);
  }
  if ( v10 )
  {
    LOBYTE(v9) = 1;
    CUtlBuffer::CUtlBuffer(&v28, 0, 0, v9);
    CStringCharConversion = GetCStringCharConversion();
    v12 = (struct CUtlCharConversion *)CStringCharConversion;
    if ( (unsigned int)sub_140070920(a1, a2, (__int64)&v28) == 2 )
    {
      v14 = 0;
      if ( *(_BYTE *)(a2 + 24) )
      {
LABEL_34:
        v13 = 1;
      }
      else
      {
        while ( 1 )
        {
          v15 = sub_140070920(a1, a2, (__int64)&v28);
          if ( ((v15 + 1) & 0xFFFFFFF7) == 0 )
            break;
          if ( v15 == 3 )
            goto LABEL_34;
          if ( v14 > 0 )
          {
            if ( v15 != 4 )
            {
              sub_140070DA0((__int64)qword_14010A1C0, (__int64)"Expecting ',', didn't find it!");
              v13 = 0;
              goto LABEL_35;
            }
            v15 = sub_140070920(a1, a2, (__int64)&v28);
          }
          if ( v15 != 5 )
          {
            sub_140070DA0((__int64)qword_14010A1C0, (__int64)"Expecting element type, didn't find it!");
            v13 = 0;
            goto LABEL_35;
          }
          CUtlBuffer::GetDelimitedString((CUtlBuffer *)&v28, v12, Str, 256);
          if ( !strcmp(
                  Str,
                  (const char *)(*(__int64 (__fastcall **)(void *, __int64))(*(_QWORD *)off_14010A040 + 200LL))(
                                  off_14010A040,
                                  1)) )
          {
            if ( (unsigned int)sub_140070920(a1, a2, (__int64)&v28) != 5 )
            {
              sub_140070DA0((__int64)qword_14010A1C0, (__int64)"Expecting element reference, didn't find it!");
              v13 = 0;
              goto LABEL_35;
            }
            CUtlBuffer::GetDelimitedString((CUtlBuffer *)&v28, v12, v33, 256);
            if ( v33[0] )
            {
              if ( !(unsigned __int8)UniqueIdFromString(v31, v33, 0) )
              {
                sub_140070DA0((__int64)qword_14010A1C0, (__int64)"Encountered invalid element ID data!");
                v13 = 0;
                goto LABEL_35;
              }
              sub_14007A780(a1 + 8, v10, v31);
            }
            else
            {
              sub_14007A8E0(a1 + 8, v10, 0xFFFFFFFFLL);
            }
          }
          else
          {
            v16 = nullptr;
            if ( *(int *)(a1 + 156) < 4 )
            {
              v17 = strchr(Str, 58);
              if ( v17 )
              {
                *v17 = 0;
                v16 = v17 + 1;
              }
            }
            if ( !sub_140072790(a1, a2, Str, &v34, 0) )
              goto LABEL_44;
            if ( v16 )
            {
              v18 = sub_14007B8F0(a1 + 8, v34);
              if ( v18 )
              {
                (*(void (__fastcall **)(void *, __int64 *, char *))(*(_QWORD *)off_14010A040 + 424LL))(
                  off_14010A040,
                  &v26,
                  v16);
                (*(void (__fastcall **)(void *, __int64 *, const char *))(*(_QWORD *)off_14010A040 + 424LL))(
                  off_14010A040,
                  &v21,
                  "_linked_type_");
                v24 = v21;
                v19 = sub_140029E80(v18, &v24);
                if ( v19 || (v25 = v21, (v19 = sub_140029AA0(v18, &v25, 5u)) != nullptr) )
                  sub_140032480((__int64)v19, &v26);
              }
            }
            sub_14007A8E0(a1 + 8, v10, v34);
            v12 = (struct CUtlCharConversion *)CStringCharConversion;
          }
          ++v14;
          if ( *(_BYTE *)(a2 + 24) )
            goto LABEL_34;
        }
        sub_140070DA0((__int64)qword_14010A1C0, (__int64)"Expecting ']', didn't find it!");
LABEL_44:
        v13 = 0;
      }
    }
    else
    {
      sub_140070DA0((__int64)qword_14010A1C0, (__int64)"Expecting '[', didn't find it!");
      v13 = 0;
    }
LABEL_35:
    v28 = 0;
    if ( (v29 & 0x7FFFFFFF) != 0 && v29 >= 0 )
      (*(void (__fastcall **)(_QWORD, __int64))(*g_pMemAlloc + 24LL))(g_pMemAlloc, v30);
    return v13;
  }
  else
  {
    sub_140070DA0(
      (__int64)qword_14010A1C0,
      (__int64)"Attempted to read an attribute (\"%s\") of an inappropriate type!\n",
      a4);
    return 0;
  }
}

// ==== sub_140072FF0 @ 140072ff0 
char __fastcall sub_140072FF0(__int64 a1, __int64 a2, unsigned int a3, const char *a4, char *Str)
{
  const char *v5; // rsi
  _QWORD *v6; // rbx
  char *v11; // rdi
  char *v12; // rax
  __int64 v13; // rbp
  _QWORD *v14; // rax
  char v16; // si
  __int64 v17; // rax
  int v18; // eax
  _QWORD *v19; // rax
  __int64 v20; // [rsp+30h] [rbp-48h] BYREF
  __int64 v21; // [rsp+38h] [rbp-40h] BYREF
  __int64 v22; // [rsp+40h] [rbp-38h] BYREF
  __int64 v23; // [rsp+48h] [rbp-30h] BYREF
  unsigned int v24; // [rsp+80h] [rbp+8h] BYREF

  v5 = Str;
  v6 = nullptr;
  v11 = nullptr;
  if ( *(int *)(a1 + 156) < 4 )
  {
    v12 = strchr(Str, 58);
    if ( v12 )
    {
      *v12 = 0;
      v11 = v12 + 1;
    }
  }
  v13 = sub_14007B8F0(a1 + 8, a3);
  (*(void (__fastcall **)(void *, __int64 *, const char *))(*(_QWORD *)off_14010A040 + 424LL))(off_14010A040, &v21, a4);
  v22 = v21;
  v14 = sub_140029E80(v13, &v22);
  if ( v14 )
  {
    if ( (*((_DWORD *)v14 + 7) & 0x3F) == 1 )
      v6 = v14;
  }
  else
  {
    v23 = v21;
    v6 = sub_140029AA0(v13, &v23, 1u);
  }
  if ( v6 )
  {
    v16 = sub_140072790(a1, a2, v5, &v24, 0);
    if ( v16 )
    {
      v17 = sub_14007B8F0(a1 + 8, v24);
      if ( v17 )
        v18 = sub_14002A730(v17);
      else
        v18 = -1;
      LODWORD(v20) = v18;
      sub_140033020((__int64)v6, &v20);
      if ( v11 )
      {
        (*(void (__fastcall **)(void *, __int64 *, char *))(*(_QWORD *)off_14010A040 + 424LL))(off_14010A040, &v20, v11);
        (*(void (__fastcall **)(void *, __int64 *, const char *))(*(_QWORD *)off_14010A040 + 424LL))(
          off_14010A040,
          &v21,
          "_linked_type_");
        v23 = v21;
        v19 = sub_140029E80(v13, &v23);
        if ( v19 || (v22 = v21, (v19 = sub_140029AA0(v13, &v22, 5u)) != nullptr) )
          sub_140032480((__int64)v19, &v20);
      }
    }
    return v16;
  }
  else
  {
    sub_140070DA0(
      (__int64)qword_14010A1C0,
      (__int64)"Attempted to read an attribute (\"%s\") of unknown type %s!\n",
      a4,
      v5);
    return 0;
  }
}

// ==== sub_1400731E0 @ 1400731e0 
__int64 __fastcall sub_1400731E0(_DWORD *a1, __int64 a2, unsigned int a3, int a4, __int64 *a5, int a6)
{
  __int64 *v6; // r12
  _QWORD *v9; // rbp
  char *v10; // rax
  unsigned int v11; // esi
  __int64 v12; // r9
  char v13; // al
  char v14; // r15
  unsigned __int8 i; // r14
  __int64 v16; // rax
  __int64 v17; // rbx
  _QWORD *v18; // rax
  __int64 v19; // rax
  int v20; // eax
  int v21; // ebx
  __int64 v22; // rax
  __int64 v23; // rsi
  __int64 *v25; // [rsp+70h] [rbp+8h] BYREF
  __int64 *v26; // [rsp+78h] [rbp+10h] BYREF
  unsigned int v27; // [rsp+80h] [rbp+18h] BYREF

  v6 = a5;
  v9 = nullptr;
  *a5 = 0;
  a1[41] = a4;
  a1[42] = a3;
  v10 = (char *)(*(__int64 (__fastcall **)(void *, _QWORD))(*(_QWORD *)off_14010A040 + 808LL))(off_14010A040, a3);
  dword_14010A3D0 = 0;
  off_14010A3C0 = v10;
  v11 = -1;
  dword_14010A3C8 = 1;
  a1[38] = -1;
  sub_14007AFC0(a1 + 2);
  v13 = 1;
  v14 = a6;
  for ( i = 1; !*(_BYTE *)(a2 + 24); v13 = 0 )
  {
    LOBYTE(a6) = 0;
    LOBYTE(v12) = v13 && (int)a1[39] >= 3;
    i = sub_1400725E0((__int64)a1, a2, &v27, v12, (char *)&a6);
    if ( !i || v27 == -1 )
      break;
    if ( (_BYTE)a6 )
    {
      v11 = v27;
      if ( (v14 & 1) != 0 )
        goto LABEL_15;
    }
    else if ( a1[38] == -1 )
    {
      a1[38] = v27;
    }
  }
  if ( (v14 & 1) != 0 )
  {
LABEL_15:
    a1[38] = v11;
    sub_14007C270(a1 + 2);
    *v6 = sub_14007B8F0(a1 + 2, (unsigned int)a1[38]);
  }
  else
  {
    sub_14007C270(a1 + 2);
    v16 = sub_14007B8F0(a1 + 2, (unsigned int)a1[38]);
    *v6 = v16;
    v17 = v16;
    if ( v11 != -1 )
    {
      (*(void (__fastcall **)(void *, __int64 **, const char *))(*(_QWORD *)off_14010A040 + 424LL))(
        off_14010A040,
        &a5,
        "$prefix_attribute$");
      v25 = a5;
      v18 = sub_140029E80(v17, &v25);
      if ( v18 )
      {
        if ( (*((_DWORD *)v18 + 7) & 0x3F) == 1 )
          v9 = v18;
      }
      else
      {
        v26 = a5;
        v9 = sub_140029AA0(v17, (__int64 *)&v26, 1u);
      }
      v19 = sub_14007B8F0(a1 + 2, v11);
      if ( (*((_DWORD *)v9 + 7) & 0x3F) == 1 )
      {
        if ( v19 )
          v20 = sub_14002A730(v19);
        else
          v20 = -1;
        a6 = v20;
        sub_140033020((__int64)v9, &a6);
      }
    }
  }
  v21 = (a1[2] != 0) - 1;
  if ( a1[2] )
  {
    do
    {
      v22 = sub_14007B8F0(a1 + 2, (unsigned int)v21);
      v23 = v22;
      if ( v22 )
      {
        sub_140029D00(v22);
        sub_14002A1B0(v23);
      }
      ++v21;
    }
    while ( v21 >= 0 && v21 < a1[2] );
  }
  a1[42] = -1;
  sub_140027AC0((__int64)off_14010A050);
  sub_14007AFC0(a1 + 2);
  return i;
}

// ==== sub_1400734D0 @ 1400734d0 
_BOOL8 __fastcall sub_1400734D0(__int64 a1, CUtlBuffer *a2, __int64 a3)
{
  int v3; // r12d
  __int64 v5; // r15
  CUtlBuffer *v6; // r14
  __int64 v7; // r13
  _QWORD *v8; // rax
  _QWORD *v9; // rax
  int *v10; // rax
  __int64 v11; // rax
  __int64 v12; // rbx
  unsigned __int8 (__fastcall *v13)(__int64, __int64 *); // r8
  bool v14; // bl
  int v15; // esi
  float v16; // xmm1_4
  float v17; // xmm0_4
  __int64 v18; // rdx
  __int64 v19; // rsi
  _QWORD *ThreadLocalStoragePointer; // r15
  __int64 v21; // r14
  __int64 v22; // rax
  __int64 v23; // rbx
  __int64 v24; // rdi
  int v25; // ecx
  __int64 *v26; // rdx
  const char *v27; // rbx
  const char *v28; // rax
  const char *v29; // r8
  __int64 v30; // rbx
  __int64 v31; // rdi
  __int64 v32; // rbx
  const char *v33; // rdx
  __int64 v34; // rax
  int v35; // eax
  int v36; // esi
  __int64 v37; // rdi
  __int64 v38; // rax
  __int64 v39; // rbx
  int v40; // eax
  int v41; // eax
  int v42; // edi
  __int64 v43; // rbx
  __int64 v44; // rax
  _BYTE v46[4]; // [rsp+38h] [rbp-D0h] BYREF
  int v47; // [rsp+3Ch] [rbp-CCh]
  __int128 v48; // [rsp+40h] [rbp-C8h] BYREF
  __int64 v49; // [rsp+50h] [rbp-B8h] BYREF
  __int64 v50; // [rsp+58h] [rbp-B0h]
  __int64 v51; // [rsp+60h] [rbp-A8h]
  _QWORD v52[2]; // [rsp+68h] [rbp-A0h] BYREF
  __int128 v53; // [rsp+78h] [rbp-90h]
  __int64 v54; // [rsp+88h] [rbp-80h]
  __int64 v55; // [rsp+90h] [rbp-78h]
  __int64 v56; // [rsp+98h] [rbp-70h]
  int v57; // [rsp+A0h] [rbp-68h]
  int v58; // [rsp+A4h] [rbp-64h]
  __int64 v59; // [rsp+A8h] [rbp-60h]
  _QWORD v60[2]; // [rsp+B8h] [rbp-50h] BYREF
  __int128 v61; // [rsp+C8h] [rbp-40h]
  __int64 v62; // [rsp+D8h] [rbp-30h]
  __int64 v63; // [rsp+E0h] [rbp-28h]
  __int64 v64; // [rsp+E8h] [rbp-20h]
  int v65; // [rsp+F0h] [rbp-18h]
  int v66; // [rsp+F4h] [rbp-14h]
  __int64 v67; // [rsp+F8h] [rbp-10h]
  char v68[8]; // [rsp+108h] [rbp+0h] BYREF
  __int64 v69; // [rsp+110h] [rbp+8h] BYREF
  __int64 v72; // [rsp+180h] [rbp+78h] BYREF

  v3 = 0;
  v5 = a1;
  v69 = 0;
  v6 = a2;
  v50 = 0;
  v7 = 0;
  v51 = 0;
  LODWORD(v49) = 0;
  v8 = (_QWORD *)(*(__int64 (__fastcall **)(void *, __int64 *, const char *))(*(_QWORD *)off_14010A040 + 424LL))(
                   off_14010A040,
                   &v72,
                   "$prefix_attribute$");
  v9 = sub_140029E80(a3, v8);
  if ( v9 && (*((_DWORD *)v9 + 7) & 0x3F) != 1 || !v9 || (*((_DWORD *)v9 + 7) & 0x3F) != 1 )
    goto LABEL_12;
  v10 = sub_14001A310((__int64)v9);
  v11 = (*(__int64 (__fastcall **)(void *, _QWORD))(*(_QWORD *)off_14010A040 + 168LL))(
          off_14010A040,
          (unsigned int)*v10);
  v12 = v11;
  if ( !v11
    || (v13 = *(unsigned __int8 (__fastcall **)(__int64, __int64 *))(*(_QWORD *)v11 + 32LL),
        v72 = qword_140111670,
        !v13(v11, &v72)) )
  {
    v12 = 0;
  }
  if ( v12 )
  {
    sub_14004D8E0((__int64)v6, 1);
    sub_1400760D0(v5, (_DWORD)v6, 0, 0, v12, (__int64)&v49);
    v7 = v50;
    if ( *((_BYTE *)v6 + 24) )
    {
      v14 = 0;
      goto LABEL_55;
    }
    v69 = v50;
  }
  else
  {
LABEL_12:
    sub_14004D8E0((__int64)v6, 0);
  }
  v52[0] = 0;
  v54 = 0;
  v52[1] = 0;
  v53 = 0;
  v55 = 0;
  v56 = 0;
  v58 = 0;
  v59 = -1;
  v57 = -1;
  sub_140074590(v52, a3);
  v15 = v58;
  v47 = v58;
  v16 = (float)v58;
  if ( (float)v58 < 0.0 )
    v17 = sqrtf(v16);
  else
    v17 = fsqrt(v16);
  v60[0] = 0;
  v60[1] = 0;
  v63 = 0;
  v18 = (unsigned int)(int)(float)(v17 * 10.0);
  v64 = 0;
  v66 = 0;
  v67 = -1;
  v65 = -1;
  v61 = 0;
  if ( (int)v18 < 1500 )
    v18 = 1500;
  v62 = 0;
  sub_140074930(v60, v18);
  LODWORD(v72) = 0;
  if ( v58 )
  {
    v19 = (unsigned int)TlsIndex;
    ThreadLocalStoragePointer = NtCurrentTeb()->ThreadLocalStoragePointer;
    v21 = 0;
    do
    {
      v22 = v56;
      if ( (v55 & 0x7FFFFFFF00000000LL) == 0 )
        v22 = 0;
      v23 = *(_QWORD *)(v21 + v22);
      *(_QWORD *)&v48 = *(_QWORD *)(v23 + 80);
      sub_140075540(v60, &v48, v68, 0);
      *(_QWORD *)&v48 = *(_QWORD *)(v23 + 24);
      sub_140075540(v60, &v48, v46, 0);
      v24 = sub_14002A2A0(v23);
      if ( v24 )
      {
        do
        {
          *(_QWORD *)&v48 = *(_QWORD *)(v24 + 32);
          sub_140075540(v60, &v48, v46, 0);
          if ( (*(_BYTE *)(v24 + 28) & 0x3F) == 5 )
          {
            if ( dword_140111AF0 > *(_DWORD *)(ThreadLocalStoragePointer[v19] + 56LL) )
            {
              Init_thread_header(&dword_140111AF0);
              if ( dword_140111AF0 == -1 )
              {
                qword_140111AE8 = 0;
                qword_140111AE0 = 0;
                Init_thread_footer(&dword_140111AF0);
              }
            }
            v25 = *(_DWORD *)(v24 + 28) & 0x3F;
            if ( v25 == 5 )
            {
              v26 = *(__int64 **)(v24 + 8);
            }
            else
            {
              v27 = sub_14003E690(v25);
              v28 = sub_14003E690(5);
              v29 = (const char *)&unk_1400EB742;
              if ( *(_QWORD *)(v24 + 32) )
                v29 = *(const char **)(v24 + 32);
              Msg(
                " * Requested DmAttribute of value of type \"%s\" From DmAttribute \"%s\" which is type \"%s\"\n",
                v28,
                v29,
                v27);
              v26 = &qword_140111AE0;
            }
            sub_140075540(v60, v26, v46, 0);
          }
          v24 = *(_QWORD *)v24;
        }
        while ( v24 );
        v3 = v72;
      }
      ++v3;
      v21 += 16;
      LODWORD(v72) = v3;
    }
    while ( v3 != v58 );
    v6 = a2;
    v7 = v69;
    v5 = a1;
    v15 = v47;
  }
  v30 = v66;
  sub_14004D8E0((__int64)v6, v66);
  v31 = v30;
  if ( (int)v30 > 0 )
  {
    v32 = 0;
    do
    {
      v33 = (const char *)&unk_1400EB742;
      v34 = v64;
      if ( (v63 & 0x7FFFFFFF00000000LL) == 0 )
        v34 = 0;
      if ( *(_QWORD *)(v32 + v34) )
        v33 = *(const char **)(v32 + v34);
      CUtlBuffer::PutString(v6, v33);
      v32 += 16;
      --v31;
    }
    while ( v31 );
  }
  sub_14004D8E0((__int64)v6, v15);
  v35 = v58;
  v36 = 0;
  if ( v58 )
  {
    v37 = 0;
    do
    {
      v38 = v56;
      if ( (v55 & 0x7FFFFFFF00000000LL) == 0 )
        v38 = 0;
      v39 = *(_QWORD *)(v37 + v38);
      v72 = *(_QWORD *)(v39 + 80);
      v40 = sub_140074CA0(v60, &v72);
      sub_14004D8E0((__int64)v6, v40);
      v72 = *(_QWORD *)(v39 + 24);
      v41 = sub_140074CA0(v60, &v72);
      sub_14004D8E0((__int64)v6, v41);
      v48 = *(_OWORD *)sub_140075DE0(&v69, v39 + 8, &v49, *(unsigned int *)(v5 + 16));
      CUtlBuffer::Put(v6, &v48, 16);
      v35 = v58;
      v37 += 16;
      ++v36;
    }
    while ( v36 != v58 );
    v7 = v50;
  }
  v42 = 0;
  if ( v35 )
  {
    v43 = 0;
    do
    {
      v44 = v56;
      if ( (v55 & 0x7FFFFFFF00000000LL) == 0 )
        v44 = 0;
      sub_1400760D0(v5, (_DWORD)v6, (unsigned int)v52, (unsigned int)v60, *(_QWORD *)(v43 + v44), (__int64)&v49);
      ++v42;
      v43 += 16;
    }
    while ( v42 != v58 );
    v7 = v50;
  }
  v14 = *((_BYTE *)v6 + 24) == 0;
  sub_140074110(v60);
  sub_140074110(v52);
LABEL_55:
  if ( (v51 & 0xC000000000000000uLL) == 0 && v7 )
    (*(void (__fastcall **)(_QWORD, __int64))(*g_pMemAlloc + 24LL))(g_pMemAlloc, v7);
  return v14;
}

// ==== sub_140073A60 @ 140073a60 
char __fastcall sub_140073A60(
        _DWORD *a1,
        __int64 a2,
        __int64 a3,
        int a4,
        __int64 a5,
        unsigned int a6,
        unsigned int a7,
        int a8,
        __int64 *a9,
        char a10)
{
  __int64 v14; // rax
  unsigned int v15; // r8d
  __int64 v16; // r15
  char v17; // r12
  __int64 *v18; // rdx
  int v20; // r13d
  int v21; // r12d
  unsigned int v22; // eax
  __int64 v23; // rdx
  unsigned int v24; // ebx
  unsigned int v25; // r13d
  char *v26; // rax
  __int64 *v27; // rsi
  char v28; // bl
  __int64 v29; // rbx
  _QWORD *v30; // rax
  _QWORD *v31; // rbx
  int v32; // r10d
  __int64 v33; // r8
  int v34; // r9d
  int v35; // ecx
  int v36; // r11d
  __int64 v37; // rdx
  bool v38; // cf
  __int64 v39; // rax
  __int64 v40; // rax
  int v41; // [rsp+30h] [rbp-59h]
  __int64 v42; // [rsp+40h] [rbp-49h] BYREF
  __int64 v43; // [rsp+48h] [rbp-41h] BYREF
  __int64 v44[2]; // [rsp+50h] [rbp-39h] BYREF
  char v45[8]; // [rsp+60h] [rbp-29h] BYREF
  __int64 v46; // [rsp+68h] [rbp-21h]
  __int64 v47; // [rsp+70h] [rbp-19h]
  int v48; // [rsp+78h] [rbp-11h]
  int v49; // [rsp+7Ch] [rbp-Dh]
  int v50; // [rsp+80h] [rbp-9h]
  __int64 v51; // [rsp+C0h] [rbp+37h] BYREF

  v14 = (**(__int64 (__fastcall ***)(_DWORD *))a1)(a1);
  if ( (unsigned int)V_stricmp_fast(a3, v14)
    || a4 < 0
    || a4 > (*(int (__fastcall **)(_DWORD *))(*(_QWORD *)a1 + 32LL))(a1) )
  {
    return 0;
  }
  v15 = a7;
  v16 = 0;
  a1[2] = a4;
  v42 = 0;
  if ( a4 >= 7 )
  {
    sub_1400774E0((__int64)a1, (CUtlBuffer *)a2, v15, 3, &v42, 0, a4, 1);
    v15 = a7;
    v16 = v42;
  }
  v17 = a10;
  if ( (a10 & 1) != 0 )
  {
    v18 = a9;
    *a9 = v16;
    if ( (v17 & 2) != 0 )
      return 1;
    else
      return (*(__int64 (__fastcall **)(void *, __int64, _QWORD, _QWORD, int, __int64 *))(*(_QWORD *)off_14010A040
                                                                                        + 352LL))(
               off_14010A040,
               a5,
               a6,
               v15,
               a8,
               v18);
  }
  else
  {
    v45[0] = 0;
    v46 = 0;
    v47 = 0;
    v48 = -1;
    v49 = 0;
    v50 = -1;
    if ( a4 >= 2 )
    {
      if ( a4 < 4 )
      {
        sub_140073E30(a2, &v51);
        v20 = (__int16)v51;
      }
      else
      {
        sub_14002EA50(a2, &v51);
        v20 = v51;
      }
      v21 = 0;
      if ( v20 > 0 )
      {
        do
        {
          v22 = CUtlBuffer::PeekStringLength((CUtlBuffer *)a2);
          v23 = 0;
          v24 = v22;
          if ( (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 )
            v23 = *(_QWORD *)(a2 + 8);
          (*(void (__fastcall **)(void *, __int64 *, __int64))(*(_QWORD *)off_14010A040 + 424LL))(
            off_14010A040,
            &v51,
            v23 + *(_DWORD *)(a2 + 16) - *(_DWORD *)(a2 + 36));
          v44[1] = v51;
          LODWORD(v44[0]) = v21;
          sub_140074E40(v45, v44);
          CUtlBuffer::SeekGet(a2, 1, v24);
          ++v21;
        }
        while ( v21 < v20 );
        v16 = v42;
      }
      v17 = a10;
    }
    v25 = a7;
    v26 = v45;
    v41 = a4;
    if ( a4 < 2 )
      v26 = nullptr;
    v27 = a9;
    if ( sub_1400774E0((__int64)a1, (CUtlBuffer *)a2, a7, a8, a9, (__int64)v26, v41, 0) )
    {
      v29 = *v27;
      if ( *v27 && v16 )
      {
        (*(void (__fastcall **)(void *, __int64 *, const char *))(*(_QWORD *)off_14010A040 + 424LL))(
          off_14010A040,
          &v42,
          "$prefix_attribute$");
        v43 = v42;
        v30 = sub_140029E80(v29, &v43);
        if ( v30 )
        {
          v31 = nullptr;
          if ( (*((_DWORD *)v30 + 7) & 0x3F) == 1 )
            v31 = v30;
        }
        else
        {
          v44[0] = v42;
          v31 = sub_140029AA0(v29, v44, 1u);
        }
        if ( (*((_DWORD *)v31 + 7) & 0x3F) == 1 )
        {
          LODWORD(v51) = sub_14002A730(v16);
          sub_140033020((__int64)v31, &v51);
        }
      }
      if ( (v17 & 2) != 0 )
        v28 = 1;
      else
        v28 = (*(__int64 (__fastcall **)(void *, __int64, _QWORD, _QWORD, int, __int64 *))(*(_QWORD *)off_14010A040
                                                                                         + 352LL))(
                off_14010A040,
                a5,
                a6,
                v25,
                a8,
                v27);
    }
    else
    {
      v28 = 0;
    }
    v32 = v46;
    v33 = v47;
    v34 = HIDWORD(v46);
    if ( (_DWORD)v46 )
    {
      v35 = 0;
      if ( (int)v46 > 0 )
      {
        v36 = v50;
        v37 = 0;
        v38 = (_DWORD)v46 != 0;
        do
        {
          if ( v38 && v35 != -1 )
          {
            v39 = v33;
            if ( (v34 & 0x7FFFFFFF) == 0 )
              v39 = 0;
            if ( *(_DWORD *)(v39 + v37) != v35 )
            {
              if ( (v34 & 0x7FFFFFFF) == 0 )
                v33 = 0;
              *(_DWORD *)(v33 + v37 + 4) = v36;
              v36 = v35;
              v40 = v47;
              if ( (v46 & 0x7FFFFFFF00000000LL) == 0 )
                v40 = 0;
              *(_DWORD *)(v40 + v37) = v35;
              v33 = v47;
              v34 = HIDWORD(v46);
              v32 = v46;
              v50 = v35;
            }
          }
          ++v35;
          v37 += 32;
          v38 = v35 < (unsigned int)v32;
        }
        while ( v35 < v32 );
      }
      v48 = -1;
      v49 = 0;
    }
    v50 = -1;
    LODWORD(v46) = 0;
    if ( (v34 & 0x7FFFFFFF) != 0 && v34 >= 0 )
      (*(void (__fastcall **)(_QWORD, __int64))(*g_pMemAlloc + 24LL))(g_pMemAlloc, v33);
    return v28;
  }
}

// ==== sub_140073E30 @ 140073e30 
char __fastcall sub_140073E30(__int64 a1, _WORD *a2)
{
  __int64 v4; // rdx
  int v5; // ebx
  __int64 v7; // rcx
  _DWORD *v8; // r8
  _BYTE *v9; // rdx
  __int64 v10; // rcx
  __int16 v11; // [rsp+50h] [rbp+8h] BYREF
  int v12; // [rsp+60h] [rbp+18h] BYREF
  __int64 v13; // [rsp+68h] [rbp+20h] BYREF

  if ( (*(_BYTE *)(a1 + 25) & 1) != 0 )
  {
    v12 = 128;
    if ( CUtlBuffer::CheckArbitraryPeekGet((CUtlBuffer *)a1, 0, &v12) )
    {
      v4 = 0;
      if ( (*(_DWORD *)(a1 + 4) & 0x7FFFFFFF) != 0 )
        v4 = *(_QWORD *)(a1 + 8);
      v13 = v4 + *(_DWORD *)(a1 + 16) - *(_DWORD *)(a1 + 36);
      v5 = v13;
      *a2 = V_StringToInt16(v13, 0, &v11, &v13, 2, 0);
      if ( (_DWORD)v13 != v5 )
      {
        *(_DWORD *)(a1 + 16) += v13 - v5;
        return v11;
      }
      return 0;
    }
LABEL_25:
    *a2 = 0;
    return 0;
  }
  if ( !CUtlBuffer::CheckGet((CUtlBuffer *)a1, 2) )
    goto LABEL_25;
  if ( (*(_BYTE *)(a1 + 56) & 1) == 0 )
  {
    if ( (*(_DWORD *)(a1 + 4) & 0x7FFFFFFF) != 0 )
      v10 = *(_QWORD *)(a1 + 8);
    else
      v10 = 0;
    v8 = (_DWORD *)(a1 + 16);
    *a2 = *(_WORD *)(*(_DWORD *)(a1 + 16) - *(_DWORD *)(a1 + 36) + v10);
    goto LABEL_24;
  }
  if ( (*(_DWORD *)(a1 + 4) & 0x7FFFFFFF) != 0 )
    v7 = *(_QWORD *)(a1 + 8);
  else
    v7 = 0;
  v8 = (_DWORD *)(a1 + 16);
  if ( !a2 )
  {
LABEL_24:
    *v8 += 2;
    return 1;
  }
  v9 = (_BYTE *)(v7 + *(_DWORD *)(a1 + 16) - *(_DWORD *)(a1 + 36));
  if ( !v9 )
    v9 = a2;
  if ( (*(_BYTE *)(a1 + 56) & 1) != 0 )
  {
    LOBYTE(v11) = v9[1];
    HIBYTE(v11) = *v9;
    *a2 = v11;
    *(_DWORD *)(a1 + 16) += 2;
    return 1;
  }
  else
  {
    if ( a2 != (_WORD *)v9 )
      *a2 = *(_WORD *)v9;
    *(_DWORD *)(a1 + 16) += 2;
    return 1;
  }
}

// ==== sub_1400760D0 @ 1400760d0 HIT
bool __fastcall sub_1400760D0(int a1, __int64 a2, __int64 a3, __int64 a4, __int64 a5, __int64 a6)
{
  __int64 v6; // r12
  unsigned __int64 v8; // r10
  __int64 v9; // rax
  void *v10; // rsp
  int v11; // r15d
  __int64 *v12; // rsi
  __int64 v13; // rdi
  int v14; // ebx
  void *v15; // r14
  const char *v16; // rcx
  __int64 v17; // rdx
  __int64 v18; // r15
  __int64 v19; // rax
  int v20; // esi
  void *v21; // rdx
  int v23; // ecx
  __int64 v24; // rdx
  __int64 v25; // rbx
  int v26; // ebx
  __int64 *v27; // rcx
  int v28; // r9d
  __int64 v29; // rdx
  __int64 v30; // r8
  __int64 v31; // rbx
  int v32; // r10d
  int v33; // edi
  int v34; // edx
  int v35; // ecx
  __int64 v36; // rcx
  __int64 v37; // rbx
  __int64 *v38; // rcx
  int v39; // r9d
  __int64 v40; // rdx
  __int64 v41; // rdx
  _BYTE *v42; // rsi
  int v43; // eax
  __int64 v44; // rcx
  _DWORD *v45; // rdi
  char *v46; // rcx
  __int64 v47; // rcx
  const char *v48; // rdx
  int v49; // ebx
  int v50; // r14d
  int v51; // eax
  __int64 v52; // rcx
  int i; // ebx
  __int64 v54; // rcx
  __int64 v55; // rcx
  int v56; // esi
  int v57; // edi
  __int64 v58; // rbx
  int v59; // ecx
  __int64 *v60; // r10
  const char *v61; // rbx
  const char *v62; // rax
  const char *v63; // r8
  __int64 v64; // r9
  int v65; // r14d
  int v66; // eax
  __int64 v67; // rcx
  __int64 v68; // rbx
  int v69; // ebx
  __int64 *v70; // rax
  int v71; // r8d
  __int64 v72; // rcx
  __int64 v73; // rdx
  __int64 v74; // rbx
  int v75; // r11d
  int v76; // edi
  int v77; // eax
  __int64 v78; // rdx
  unsigned int v79; // ecx
  int v80; // eax
  __int64 v81; // rax
  __int64 v82; // rbx
  __int64 *v83; // rax
  int v84; // r8d
  __int64 v85; // rcx
  __int64 v86; // rcx
  int v87; // eax
  __int64 v88; // rdx
  _DWORD *v89; // rcx
  char *v90; // rdx
  __int64 v91; // rdx
  __int64 *v92; // rax
  const char *v93; // rdx
  int v94; // ebx
  int *v95; // rax
  int v96; // [rsp+34h] [rbp+4h]
  int v97; // [rsp+38h] [rbp+8h]
  __int64 v98; // [rsp+40h] [rbp+10h] BYREF
  __int64 *v99; // [rsp+48h] [rbp+18h]
  __int64 v100; // [rsp+50h] [rbp+20h] BYREF
  __int64 v101; // [rsp+58h] [rbp+28h]
  char v102; // [rsp+60h] [rbp+30h] BYREF
  char v103; // [rsp+68h] [rbp+38h] BYREF
  char *v104; // [rsp+70h] [rbp+40h]

  v6 = a4;
  v8 = (8LL * (int)sub_140028BD0(a5) + 31) & 0xFFFFFFFFFFFFFFF0uLL;
  v9 = v8 + 15;
  if ( v8 + 15 < v8 )
    v9 = 0xFFFFFFFFFFFFFF0LL;
  v10 = alloca(v9 & 0xFFFFFFFFFFFFFFF0uLL);
  v11 = 0;
  v12 = &v98;
  v99 = &v98;
  v13 = sub_14002A2A0(a5);
  if ( !v13 )
    goto LABEL_15;
  while ( 1 )
  {
    if ( sub_14004B0C0(v13) )
      goto LABEL_13;
    v14 = *(_DWORD *)(v13 + 28);
    if ( (v14 & 0x80) != 0 || (v14 & 0x20000) != 0 )
      goto LABEL_13;
    v15 = *(void **)(v13 + 32);
    v16 = (const char *)&unk_1400EB742;
    if ( v15 )
      v16 = *(const char **)(v13 + 32);
    if ( !strcmp(v16, "$prefix_attribute$") )
      goto LABEL_13;
    if ( !a3 && (((v14 & 0x3F) - 1) & 0xFFFFFFDF) == 0 )
      break;
    ++v11;
    *v12++ = v13;
LABEL_13:
    v13 = *(_QWORD *)v13;
    if ( !v13 )
    {
      v12 = v99;
LABEL_15:
      sub_14004D8E0(a2, v11);
      v17 = v11 - 1;
      v98 = v17;
      if ( v11 - 1 < 0 )
        return *(_BYTE *)(a2 + 24) == 0;
      v104 = (char *)NtCurrentTeb()->ThreadLocalStoragePointer + 8 * (unsigned int)TlsIndex;
      while ( 1 )
      {
        v18 = v12[v17];
        v19 = *(_QWORD *)(v18 + 32);
        if ( !v6 )
        {
          v48 = (const char *)&unk_1400EB742;
          if ( v19 )
            v48 = *(const char **)(v18 + 32);
          CUtlBuffer::PutString((CUtlBuffer *)a2, v48);
          v45 = (_DWORD *)(a2 + 20);
          goto LABEL_90;
        }
        if ( !*(_DWORD *)(v6 + 60) )
          break;
        if ( v19 )
          v20 = *(_DWORD *)(v19 - 4);
        else
          v20 = 0;
        v23 = v20 & (*(_DWORD *)v6 - 1);
        if ( (*(_DWORD *)(v6 + 4) & 0x7FFFFFFF) != 0 )
          v24 = *(_QWORD *)(v6 + 8);
        else
          v24 = 0;
        if ( *(_DWORD *)(v24 + 4LL * v23) == -1
          || ((*(_DWORD *)(v6 + 4) & 0x7FFFFFFF) != 0 ? (v25 = *(_QWORD *)(v6 + 8)) : (v25 = 0),
              v26 = *(_DWORD *)(v25 + 4LL * v23),
              v26 == -1) )
        {
LABEL_44:
          v32 = *(_DWORD *)(v6 + 64);
          if ( v32 < 1 )
            v32 = 1;
          v33 = *(int *)v6 >> 1;
          if ( v33 < v32 )
            break;
          while ( 1 )
          {
            v34 = v20 & (v33 - 1);
            v35 = *(_DWORD *)(*(_QWORD *)(v6 + 32) + 4 * ((__int64)v34 >> 5));
            if ( !_bittest(&v35, v34 & 0x1F) )
            {
              v36 = (*(_DWORD *)(v6 + 4) & 0x7FFFFFFF) != 0 ? *(_QWORD *)(v6 + 8) : 0LL;
              if ( *(_DWORD *)(v36 + 4LL * v34) != -1 )
              {
                v37 = (*(_DWORD *)(v6 + 4) & 0x7FFFFFFF) != 0 ? *(_QWORD *)(v6 + 8) : 0LL;
                v26 = *(_DWORD *)(v37 + 4LL * v34);
                if ( v26 != -1 )
                  break;
              }
            }
LABEL_67:
            v33 >>= 1;
            if ( v33 < v32 )
              goto LABEL_68;
          }
          v38 = (__int64 *)(v6 + 48);
          v39 = *(_DWORD *)(v6 + 44) & 0x7FFFFFFF;
          while ( 1 )
          {
            v40 = v39 ? *v38 : 0LL;
            if ( v19 == *(_QWORD *)(v40 + 16LL * v26) )
              break;
            if ( v39 )
            {
              v41 = *v38;
            }
            else
            {
              v41 = 0;
              v38 = (__int64 *)(v6 + 48);
            }
            v26 = *(_DWORD *)(v41 + 16LL * v26 + 12);
            if ( v26 == -1 )
              goto LABEL_67;
          }
        }
        else
        {
          v27 = (__int64 *)(v6 + 48);
          v28 = *(_DWORD *)(v6 + 44) & 0x7FFFFFFF;
          while ( 1 )
          {
            v29 = v28 ? *v27 : 0LL;
            v30 = 2LL * v26;
            if ( v19 == *(_QWORD *)(v29 + 16LL * v26) )
              break;
            if ( v28 )
            {
              v31 = *v27;
            }
            else
            {
              v31 = 0;
              v27 = (__int64 *)(v6 + 48);
            }
            v26 = *(_DWORD *)(v31 + 8 * v30 + 12);
            if ( v26 == -1 )
              goto LABEL_44;
          }
        }
LABEL_69:
        v42 = (_BYTE *)(a2 + 25);
        if ( (*(_BYTE *)(a2 + 25) & 1) != 0 )
        {
          CUtlBuffer::Printf((CUtlBuffer *)a2, "%d", v26);
LABEL_86:
          v45 = (_DWORD *)(a2 + 20);
          goto LABEL_91;
        }
        if ( !CUtlBuffer::CheckPut((CUtlBuffer *)a2, 4) )
          goto LABEL_86;
        v43 = *(_DWORD *)(a2 + 4) & 0x7FFFFFFF;
        if ( (*(_BYTE *)(a2 + 56) & 1) == 0 )
        {
          if ( v43 )
            v47 = *(_QWORD *)(a2 + 8);
          else
            v47 = 0;
          v45 = (_DWORD *)(a2 + 20);
          *(_DWORD *)(v47 + *(_DWORD *)(a2 + 20) - *(_DWORD *)(a2 + 36)) = v26;
LABEL_84:
          *v45 += 4;
          CUtlBuffer::AddNullTermination((CUtlBuffer *)a2);
          goto LABEL_90;
        }
        if ( v43 )
          v44 = *(_QWORD *)(a2 + 8);
        else
          v44 = 0;
        v45 = (_DWORD *)(a2 + 20);
        v46 = (char *)(*(_DWORD *)(a2 + 20) - *(_DWORD *)(a2 + 36) + v44);
        if ( !v46 )
          goto LABEL_84;
        if ( (*(_BYTE *)(a2 + 56) & 1) != 0 )
        {
          LOBYTE(v96) = HIBYTE(v26);
          BYTE1(v96) = BYTE2(v26);
          BYTE2(v96) = BYTE1(v26);
          HIBYTE(v96) = v26;
          *(_DWORD *)v46 = v96;
          *v45 += 4;
          CUtlBuffer::AddNullTermination((CUtlBuffer *)a2);
        }
        else
        {
          if ( v46 == &v102 )
            goto LABEL_84;
          *(_DWORD *)v46 = v26;
          *v45 += 4;
          CUtlBuffer::AddNullTermination((CUtlBuffer *)a2);
        }
LABEL_90:
        v42 = (_BYTE *)(a2 + 25);
LABEL_91:
        v49 = *(_DWORD *)(a2 + 28);
        v50 = *(_DWORD *)(v18 + 28) & 0x3F;
        if ( !v49 )
          goto LABEL_109;
        if ( (*v42 & 1) != 0
          && (v45 = (_DWORD *)(a2 + 20), (v51 = *(_DWORD *)(a2 + 20) - *(_DWORD *)(a2 + 36)) != 0)
          && ((*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 ? (v52 = *(_QWORD *)(a2 + 8)) : (v52 = 0),
              *(_BYTE *)(v51 + v52 - 1) == 10) )
        {
          v45 = (_DWORD *)(a2 + 20);
        }
        else if ( *v45 )
        {
          goto LABEL_109;
        }
        if ( (_BYTE)v50 != 10 && (*v42 & 0x10) == 0 )
        {
          for ( i = v49 - 1; i >= 0; --i )
          {
            if ( CUtlBuffer::CheckPut((CUtlBuffer *)a2, 1) )
            {
              if ( (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 )
                v54 = *(_QWORD *)(a2 + 8);
              else
                v54 = 0;
              *(_BYTE *)(*v45 - *(_DWORD *)(a2 + 36) + v54) = 9;
              ++*v45;
              CUtlBuffer::AddNullTermination((CUtlBuffer *)a2);
            }
          }
        }
LABEL_109:
        if ( CUtlBuffer::CheckPut((CUtlBuffer *)a2, 1) )
        {
          if ( (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 )
            v55 = *(_QWORD *)(a2 + 8);
          else
            v55 = 0;
          *(_BYTE *)(*(_DWORD *)(a2 + 20) - *(_DWORD *)(a2 + 36) + v55) = v50;
          ++*(_DWORD *)(a2 + 20);
          CUtlBuffer::AddNullTermination((CUtlBuffer *)a2);
        }
        if ( (*(_DWORD *)(v18 + 28) & 0x3F) == 1 )
        {
          v94 = *(_DWORD *)(*(_QWORD *)(v18 + 16) + 88LL);
          v95 = sub_14001A310(v18);
          sub_140076A30(a1, a2, a3, *v95, v94, a6);
          goto LABEL_200;
        }
        if ( (*(_DWORD *)(v18 + 28) & 0x3F) != 5 )
        {
          if ( (*(_DWORD *)(v18 + 28) & 0x3F) == 0x21 )
          {
            v56 = *(_DWORD *)(*(_QWORD *)(v18 + 16) + 88LL);
            sub_140035CE0(&v100);
            if ( (*(_BYTE *)(v18 + 28) & 0x3F) == 0x21 )
            {
              v101 = v18;
              v100 = *(_QWORD *)(v18 + 8);
              v57 = *(_DWORD *)v100;
            }
            else
            {
              v101 = 0;
              v57 = 0;
              v100 = 0;
            }
            sub_14004D8E0(a2, v57);
            v58 = 0;
            if ( v57 > 0 )
            {
              do
                sub_140076A30(a1, a2, a3, *(_DWORD *)(*(_QWORD *)(v100 + 8) + 4 * v58++), v56, a6);
              while ( v58 < v57 );
              v6 = a4;
            }
          }
          else
          {
            sub_140059260(v18, a2);
          }
          goto LABEL_200;
        }
        if ( !v6 )
        {
          v92 = sub_140030B10(v18);
          v93 = (const char *)&unk_1400EB742;
          if ( *v92 )
            v93 = (const char *)*v92;
          CUtlBuffer::PutString((CUtlBuffer *)a2, v93);
          goto LABEL_200;
        }
        if ( dword_140111AF0 > *(_DWORD *)(*(_QWORD *)v104 + 56LL) )
        {
          Init_thread_header(&dword_140111AF0);
          if ( dword_140111AF0 == -1 )
          {
            qword_140111AE8 = 0;
            qword_140111AE0 = 0;
            Init_thread_footer(&dword_140111AF0);
          }
        }
        v59 = *(_DWORD *)(v18 + 28) & 0x3F;
        if ( v59 == 5 )
        {
          v60 = *(__int64 **)(v18 + 8);
        }
        else
        {
          v61 = sub_14003E690(v59);
          v62 = sub_14003E690(5);
          v63 = (const char *)&unk_1400EB742;
          if ( *(_QWORD *)(v18 + 32) )
            v63 = *(const char **)(v18 + 32);
          Msg(
            " * Requested DmAttribute of value of type \"%s\" From DmAttribute \"%s\" which is type \"%s\"\n",
            v62,
            v63,
            v61);
          v60 = &qword_140111AE0;
        }
        if ( !*(_DWORD *)(v6 + 60) )
        {
LABEL_178:
          v69 = -1;
          goto LABEL_179;
        }
        v64 = *v60;
        if ( *v60 )
          v65 = *(_DWORD *)(v64 - 4);
        else
          v65 = 0;
        v66 = v65 & (*(_DWORD *)v6 - 1);
        if ( (*(_DWORD *)(v6 + 4) & 0x7FFFFFFF) != 0 )
          v67 = *(_QWORD *)(v6 + 8);
        else
          v67 = 0;
        if ( *(_DWORD *)(v67 + 4LL * v66) == -1
          || ((*(_DWORD *)(v6 + 4) & 0x7FFFFFFF) != 0 ? (v68 = *(_QWORD *)(v6 + 8)) : (v68 = 0),
              v69 = *(_DWORD *)(v68 + 4LL * v66),
              v69 == -1) )
        {
LABEL_154:
          v75 = *(_DWORD *)(v6 + 64);
          if ( v75 < 1 )
            v75 = 1;
          v76 = *(int *)v6 >> 1;
          if ( v76 < v75 )
            goto LABEL_178;
          while ( 1 )
          {
            v77 = v65 & (v76 - 1);
            v78 = v77;
            v79 = v77 & 0x1F;
            v80 = *(_DWORD *)(*(_QWORD *)(v6 + 32) + 4 * ((__int64)v77 >> 5));
            if ( !_bittest(&v80, v79) )
            {
              v81 = (*(_DWORD *)(v6 + 4) & 0x7FFFFFFF) != 0 ? *(_QWORD *)(v6 + 8) : 0LL;
              if ( *(_DWORD *)(v81 + 4 * v78) != -1 )
              {
                v82 = (*(_DWORD *)(v6 + 4) & 0x7FFFFFFF) != 0 ? *(_QWORD *)(v6 + 8) : 0LL;
                v69 = *(_DWORD *)(v82 + 4 * v78);
                if ( v69 != -1 )
                  break;
              }
            }
LABEL_177:
            v76 >>= 1;
            if ( v76 < v75 )
              goto LABEL_178;
          }
          v83 = (__int64 *)(v6 + 48);
          v84 = *(_DWORD *)(v6 + 44) & 0x7FFFFFFF;
          while ( 1 )
          {
            v85 = v84 ? *v83 : 0LL;
            if ( v64 == *(_QWORD *)(v85 + 16LL * v69) )
              break;
            if ( v84 )
            {
              v86 = *v83;
            }
            else
            {
              v86 = 0;
              v83 = (__int64 *)(v6 + 48);
            }
            v69 = *(_DWORD *)(v86 + 16LL * v69 + 12);
            if ( v69 == -1 )
              goto LABEL_177;
          }
        }
        else
        {
          v70 = (__int64 *)(v6 + 48);
          v71 = *(_DWORD *)(v6 + 44) & 0x7FFFFFFF;
          while ( 1 )
          {
            v72 = v71 ? *v70 : 0LL;
            v73 = 2LL * v69;
            if ( v64 == *(_QWORD *)(v72 + 16LL * v69) )
              break;
            if ( v71 )
            {
              v74 = *v70;
            }
            else
            {
              v74 = 0;
              v70 = (__int64 *)(v6 + 48);
            }
            v69 = *(_DWORD *)(v74 + 8 * v73 + 12);
            if ( v69 == -1 )
              goto LABEL_154;
          }
        }
LABEL_179:
        if ( (*(_BYTE *)(a2 + 25) & 1) != 0 )
        {
          CUtlBuffer::Printf((CUtlBuffer *)a2, "%d", v69);
          goto LABEL_200;
        }
        if ( CUtlBuffer::CheckPut((CUtlBuffer *)a2, 4) )
        {
          v87 = *(_DWORD *)(a2 + 4) & 0x7FFFFFFF;
          if ( (*(_BYTE *)(a2 + 56) & 1) == 0 )
          {
            if ( v87 )
              v91 = *(_QWORD *)(a2 + 8);
            else
              v91 = 0;
            v89 = (_DWORD *)(a2 + 20);
            *(_DWORD *)(*(_DWORD *)(a2 + 20) - *(_DWORD *)(a2 + 36) + v91) = v69;
LABEL_194:
            *v89 += 4;
            CUtlBuffer::AddNullTermination((CUtlBuffer *)a2);
            goto LABEL_200;
          }
          if ( v87 )
            v88 = *(_QWORD *)(a2 + 8);
          else
            v88 = 0;
          v89 = (_DWORD *)(a2 + 20);
          v90 = (char *)(*(_DWORD *)(a2 + 20) - *(_DWORD *)(a2 + 36) + v88);
          if ( !v90 )
            goto LABEL_194;
          if ( (*(_BYTE *)(a2 + 56) & 1) != 0 )
          {
            LOBYTE(v97) = HIBYTE(v69);
            BYTE1(v97) = BYTE2(v69);
            BYTE2(v97) = BYTE1(v69);
            HIBYTE(v97) = v69;
            *(_DWORD *)v90 = v97;
            *v89 += 4;
            CUtlBuffer::AddNullTermination((CUtlBuffer *)a2);
          }
          else
          {
            if ( v90 == &v103 )
              goto LABEL_194;
            *(_DWORD *)v90 = v69;
            *v89 += 4;
            CUtlBuffer::AddNullTermination((CUtlBuffer *)a2);
          }
        }
LABEL_200:
        v12 = v99;
        v17 = --v98;
        if ( v98 < 0 )
          return *(_BYTE *)(a2 + 24) == 0;
      }
LABEL_68:
      v26 = -1;
      goto LABEL_69;
    }
  }
  v21 = &unk_1400EB742;
  if ( v15 )
    v21 = v15;
  Warning("Prefix element cannot contain element or element_array attributes. ('%s')", v21);
  return 0;
}

// ==== sub_140076A30 @ 140076a30 
void __fastcall sub_140076A30(__int64 a1, CUtlBuffer *a2, __int64 a3, unsigned int a4, int a5, __int64 a6)
{
  __int64 v10; // rax
  __int64 v11; // rdi
  int v12; // edx
  __int128 *v13; // rax
  __int128 *v14; // rcx
  __int128 *v15; // rax
  __int128 v16; // [rsp+20h] [rbp-68h] BYREF
  __int128 v17; // [rsp+30h] [rbp-58h] BYREF
  _BYTE v18[16]; // [rsp+40h] [rbp-48h] BYREF
  char v19[48]; // [rsp+50h] [rbp-38h] BYREF

  if ( a4 == -1 )
  {
    sub_14004D8E0((__int64)a2, -1);
    return;
  }
  v10 = (*(__int64 (__fastcall **)(void *, _QWORD))(*(_QWORD *)off_14010A040 + 168LL))(off_14010A040, a4);
  *(_QWORD *)&v16 = v10;
  v11 = v10;
  if ( !v10 )
  {
    *(_QWORD *)&v16 = 0;
    if ( !sub_14001F740(off_14010A038, a4, &v16) || !(_QWORD)v16 )
    {
      v12 = -1;
      goto LABEL_12;
    }
    sub_14004D8E0((__int64)a2, -2);
    v15 = (__int128 *)sub_140075DE0(v18, v16, a6, *(unsigned int *)(a1 + 16));
    v14 = &v17;
    v17 = *v15;
LABEL_10:
    UniqueIdToString(v14, v19, 40);
    CUtlBuffer::PutString(a2, v19);
    return;
  }
  if ( *(_DWORD *)(v10 + 88) != a5 )
  {
    sub_14004D8E0((__int64)a2, -2);
    v13 = (__int128 *)sub_140075DE0(&v17, v11 + 8, a6, *(unsigned int *)(a1 + 16));
    v14 = &v16;
    v16 = *v13;
    goto LABEL_10;
  }
  v12 = sub_140074AD0(a3, &v16);
LABEL_12:
  sub_14004D8E0((__int64)a2, v12);
}

// ==== sub_140076BA0 @ 140076ba0 HIT
_BOOL8 __fastcall sub_140076BA0(__int64 a1, __int64 a2, __int64 a3, __int64 a4, __int64 a5, int a6, char a7)
{
  __int64 v7; // rbx
  __int64 v9; // rsi
  __int64 v10; // r15
  const char *v11; // r13
  void *v12; // rbx
  const char *v13; // r12
  __int64 v14; // rax
  __int64 v15; // rdx
  char v16; // dl
  int v17; // r9d
  unsigned int v18; // r14d
  void *v19; // r8
  __int64 v20; // r8
  _QWORD *v21; // rsi
  _QWORD *v22; // rax
  __int64 v23; // r15
  __int64 v24; // rbx
  const char *v25; // rbx
  const char *v26; // rax
  const char *v27; // r8
  int v28; // edx
  __int64 v29; // rcx
  bool v30; // bl
  const char *v32; // rax
  const char *v33; // rcx
  void *v34; // r8
  int v35; // esi
  int v36; // ebx
  void *v37; // r8
  __int64 v38; // rax
  __int64 v39; // rax
  __int64 v40; // rcx
  void *v41; // r8
  int v42; // eax
  __int64 v43; // rcx
  const char *v44; // rax
  const char *v45; // rax
  const char *v46; // rax
  void *v47; // [rsp+38h] [rbp-D0h] BYREF
  int v48; // [rsp+40h] [rbp-C8h] BYREF
  int v49; // [rsp+44h] [rbp-C4h] BYREF
  int v50; // [rsp+48h] [rbp-C0h]
  int v51; // [rsp+4Ch] [rbp-BCh] BYREF
  int v52; // [rsp+50h] [rbp-B8h] BYREF
  unsigned int v53; // [rsp+54h] [rbp-B4h] BYREF
  int v54; // [rsp+58h] [rbp-B0h] BYREF
  int v55; // [rsp+5Ch] [rbp-ACh] BYREF
  __int64 v56; // [rsp+60h] [rbp-A8h] BYREF
  __int64 v57; // [rsp+68h] [rbp-A0h] BYREF
  unsigned int *v58; // [rsp+70h] [rbp-98h] BYREF
  void *v59; // [rsp+80h] [rbp-88h] BYREF
  void *v60; // [rsp+88h] [rbp-80h] BYREF
  _BYTE v61[8]; // [rsp+90h] [rbp-78h] BYREF
  _BYTE v62[8]; // [rsp+98h] [rbp-70h] BYREF
  __int64 v63; // [rsp+A0h] [rbp-68h] BYREF
  _BYTE v64[16]; // [rsp+A8h] [rbp-60h] BYREF
  _BYTE v65[16]; // [rsp+B8h] [rbp-50h] BYREF
  _BYTE v66[16]; // [rsp+C8h] [rbp-40h] BYREF
  char v67[48]; // [rsp+D8h] [rbp-30h] BYREF
  char v68[1016]; // [rsp+108h] [rbp+0h] BYREF

  v7 = a1;
  v9 = a3;
  v47 = nullptr;
  CUtlString::SetLength((CUtlString *)&v47, 1024);
  sub_14002EA50(a2, &v51);
  v50 = 0;
  if ( v51 <= 0 )
  {
LABEL_61:
    v30 = *(_BYTE *)(a2 + 24) == 0;
    goto LABEL_62;
  }
  v10 = a5;
  v11 = (const char *)&unk_1400EB742;
  while ( 1 )
  {
    if ( v10 )
    {
      if ( a6 < 5 )
      {
        sub_140073E30(a2, &v48);
        v14 = (*(_DWORD *)(v10 + 12) & 0x7FFFFFFF) != 0 ? *(_QWORD *)(v10 + 16) : 0LL;
        v12 = *(void **)(32LL * (__int16)v48 + v14 + 24);
      }
      else
      {
        sub_14002EA50(a2, &v52);
        if ( v52 == -1 )
        {
          v12 = nullptr;
          v13 = (const char *)&unk_1400EB742;
          goto LABEL_21;
        }
        if ( v52 < 0 || v52 >= *(_DWORD *)(v10 + 28) )
        {
          *(_BYTE *)(v7 + 12) = 1;
          v13 = (const char *)&unk_1400EB742;
          v12 = nullptr;
          goto LABEL_21;
        }
        v12 = (*(_DWORD *)(v10 + 12) & 0x7FFFFFFF) != 0
            ? *(void **)(32LL * v52 + *(_QWORD *)(v10 + 16) + 24)
            : *(void **)(32LL * v52 + 0x18);
      }
      v13 = (const char *)(v12 ? v12 : &unk_1400EB742);
    }
    else
    {
      CUtlBuffer::GetString((CUtlBuffer *)a2, v68, 1024);
      v13 = v68;
      v12 = *(void **)(*(__int64 (__fastcall **)(void *, _BYTE *, char *))(*(_QWORD *)off_14010A040 + 424LL))(
                        off_14010A040,
                        v64,
                        v68);
    }
LABEL_21:
    if ( CUtlBuffer::CheckGet((CUtlBuffer *)a2, 1) )
    {
      if ( (*(_DWORD *)(a2 + 4) & 0x7FFFFFFF) != 0 )
        v15 = *(_QWORD *)(a2 + 8);
      else
        v15 = 0;
      v16 = *(_BYTE *)(*(_DWORD *)(a2 + 16) - *(_DWORD *)(a2 + 36) + v15);
      ++*(_DWORD *)(a2 + 16);
    }
    else
    {
      v16 = 0;
    }
    v17 = a6;
    if ( a6 < 9 )
    {
      if ( (unsigned __int8)(v16 - 1) > 0x1Bu )
        v18 = 0;
      else
        v18 = dword_14010A5F0[v16];
    }
    else
    {
      v18 = v16;
    }
    if ( !v18 )
    {
      v32 = *(const char **)(v9 + 24);
      v33 = "CDmSerializerBinary: Unable to read attribute '%s' of element '%s' - unknown attribute type!\n";
      goto LABEL_128;
    }
    if ( v18 == 7 && a6 < 3 )
    {
      v19 = &unk_1400EB742;
      if ( *(_QWORD *)(v9 + 24) )
        v19 = *(void **)(v9 + 24);
      Warning("CDmSerializerBinary: Removing deprecated objectid attribute '%s' of element '%s'\n", v13, v19);
      Unserialize(a2, v66);
      goto LABEL_59;
    }
    v20 = a3;
    v21 = nullptr;
    if ( a3 )
      break;
LABEL_50:
    if ( v18 == 1 )
    {
      if ( a7 )
      {
        if ( *(_QWORD *)(v20 + 24) )
          v11 = *(const char **)(v20 + 24);
        v46 = sub_14003E690(1);
        Warning(
          "CDmSerializerBinary: Encountered element attribute while reading prefix element: '%s' attribute '%s' of element '%s'\n",
          v46,
          v13,
          v11);
        v30 = 0;
        goto LABEL_62;
      }
      sub_14002EA50(a2, &v55);
      if ( v55 == -2 )
      {
        CUtlBuffer::GetString((CUtlBuffer *)a2, v67, 40);
        UniqueIdFromString(v65, v67, 40);
        v42 = sub_14001FB70((__int64)off_14010A038, (__int64)v65);
      }
      else if ( v55 >= 0 && (v43 = *(_QWORD *)(*(_QWORD *)(a4 + 8) + 8LL * v55)) != 0 )
      {
        v42 = sub_14002A730(v43);
      }
      else
      {
        v42 = -1;
      }
      LODWORD(v56) = v42;
      if ( v21 )
        sub_140033020((__int64)v21, &v56);
      goto LABEL_58;
    }
    if ( v18 == 5 )
    {
      if ( !v10 || v17 < 4 )
      {
        v29 = a2;
        if ( v21 )
        {
          if ( !(unsigned __int8)sub_1400BABA0(a2, &v47) )
          {
LABEL_66:
            v32 = *(const char **)(a3 + 24);
            v33 = "CDmSerializerBinary: Error unserializing attribute '%s' of element '%s'\n";
LABEL_128:
            if ( v32 )
              v11 = v32;
            Warning(v33, v13, v11);
            v30 = 0;
            goto LABEL_62;
          }
          v41 = &unk_1400EB742;
          if ( v47 )
            v41 = v47;
          (*(void (__fastcall **)(void *, __int64 *, void *))(*(_QWORD *)off_14010A040 + 424LL))(
            off_14010A040,
            &v63,
            v41);
          sub_140032480((__int64)v21, &v63);
        }
        else
        {
          v28 = 5;
LABEL_57:
          sub_140061230(v29, v28);
        }
LABEL_58:
        v9 = a3;
LABEL_59:
        v7 = a1;
        goto LABEL_60;
      }
      if ( v17 < 5 )
      {
        sub_140073E30(a2, &v49);
        v38 = (__int16)v49;
      }
      else
      {
        sub_14002EA50(a2, &v54);
        v38 = v54;
        if ( v54 == -1 )
        {
          v39 = 0;
          goto LABEL_98;
        }
        if ( v54 < 0 || v54 >= *(_DWORD *)(v10 + 28) )
        {
          v7 = a1;
          v39 = 0;
          *(_BYTE *)(a1 + 12) = 1;
          goto LABEL_99;
        }
      }
      if ( (*(_DWORD *)(v10 + 12) & 0x7FFFFFFF) != 0 )
        v40 = *(_QWORD *)(v10 + 16);
      else
        v40 = 0;
      v57 = 0;
      v39 = *(_QWORD *)(32 * v38 + v40 + 24);
LABEL_98:
      v7 = a1;
LABEL_99:
      v57 = v39;
      if ( !v21 )
        goto LABEL_117;
      sub_140032480((__int64)v21, &v57);
      v9 = a3;
      goto LABEL_60;
    }
    if ( v18 != 33 )
    {
      if ( v18 == 37 )
      {
        if ( v21 )
        {
          sub_140035CE0(&v58);
          sub_140044420(&v58, (__int64)v21);
          sub_140056930((__int64)&v58);
          if ( (*(_BYTE *)(a2 + 25) & 1) != 0 )
          {
            CUtlBuffer::EatWhiteSpace((CUtlBuffer *)a2);
            while ( !*(_BYTE *)(a2 + 24) )
            {
              if ( !(unsigned __int8)sub_1400BABA0(a2, &v47) )
                break;
              v34 = &unk_1400EB742;
              if ( v47 )
                v34 = v47;
              (*(void (__fastcall **)(void *, _BYTE *, void *))(*(_QWORD *)off_14010A040 + 424LL))(
                off_14010A040,
                v61,
                v34);
              sub_14003DE60(&v58, (__int64)v61);
              CUtlBuffer::EatWhiteSpace((CUtlBuffer *)a2);
            }
          }
          else
          {
            sub_14002EA50(a2, &v53);
            v35 = v53;
            if ( v53 )
            {
              sub_1400409B0((__int64 *)&v58, v53);
              v36 = 0;
              if ( v35 <= 0 )
              {
                v7 = a1;
LABEL_117:
                v9 = a3;
                goto LABEL_60;
              }
              do
              {
                if ( !(unsigned __int8)sub_1400BABA0(a2, &v47) )
                  break;
                v37 = &unk_1400EB742;
                if ( v47 )
                  v37 = v47;
                (*(void (__fastcall **)(void *, _BYTE *, void *))(*(_QWORD *)off_14010A040 + 424LL))(
                  off_14010A040,
                  v62,
                  v37);
                sub_14003DE60(&v58, (__int64)v62);
                ++v36;
              }
              while ( v36 < v35 );
            }
          }
          goto LABEL_58;
        }
        v28 = 37;
      }
      else
      {
        if ( v21 )
        {
          if ( !(unsigned __int8)sub_14006A1C0((__int64)v21, a2) )
            goto LABEL_66;
          goto LABEL_58;
        }
        v28 = v18;
      }
      v29 = a2;
      goto LABEL_57;
    }
    if ( a7 )
    {
      if ( *(_QWORD *)(v20 + 24) )
        v11 = *(const char **)(v20 + 24);
      v45 = sub_14003E690(33);
      Warning(
        "CDmSerializerBinary: Encountered element_array attribute while reading prefix element: '%s' attribute '%s' of element '%s'\n",
        v45,
        v13,
        v11);
      v30 = 0;
      goto LABEL_62;
    }
    v7 = a1;
    sub_140077330(a1, a2, v21, a4);
    v9 = a3;
LABEL_60:
    if ( ++v50 >= v51 )
      goto LABEL_61;
  }
  v59 = v12;
  v22 = sub_140029E80(a3, &v59);
  v23 = (__int64)v22;
  if ( v22 )
  {
    if ( (*((_DWORD *)v22 + 7) & 0x3F) != v18 )
    {
      v24 = a3;
      goto LABEL_45;
    }
    v21 = v22;
LABEL_49:
    v10 = a5;
    v20 = a3;
    v17 = a6;
    goto LABEL_50;
  }
  v60 = v12;
  v24 = a3;
  v21 = sub_140029AA0(a3, (__int64 *)&v60, v18);
  if ( v21 )
    goto LABEL_49;
LABEL_45:
  if ( v23 )
  {
    v25 = sub_140043DF0(v23);
    v26 = sub_14003E690(v18);
    v27 = (const char *)&unk_1400EB742;
    if ( *(_QWORD *)(a3 + 24) )
      v27 = *(const char **)(a3 + 24);
    Warning("CDmSerializerBinary: Attribute '%s' of element '%s' read as '%s' but expected '%s'\n", v13, v27, v26, v25);
    goto LABEL_49;
  }
  if ( *(_QWORD *)(v24 + 24) )
    v11 = *(const char **)(v24 + 24);
  v44 = sub_14003E690(v18);
  Warning("CDmSerializerBinary: Unknown error reading '%s' attribute '%s' of element '%s'\n", v44, v13, v11);
  v30 = 0;
LABEL_62:
  if ( v47 )
    CUtlString::FreeMemoryBlock((CUtlString *)&v47);
  return v30;
}

// ==== sub_140077330 @ 140077330 
__int64 __fastcall sub_140077330(__int64 a1, CUtlBuffer *a2, __int64 a3, __int64 a4)
{
  __int64 v7; // rax
  __int64 v8; // rdi
  __int64 result; // rax
  int v10; // eax
  __int64 v11; // rcx
  __int64 v12; // rdi
  __int64 v13; // rcx
  int v14; // [rsp+20h] [rbp-50h] BYREF
  __int64 v15; // [rsp+28h] [rbp-48h] BYREF
  __int64 v16; // [rsp+30h] [rbp-40h]
  _BYTE v17[16]; // [rsp+38h] [rbp-38h] BYREF
  char v18[40]; // [rsp+48h] [rbp-28h] BYREF
  int v19; // [rsp+90h] [rbp+20h] BYREF

  sub_14002EA50((__int64)a2, &v19);
  if ( a3 && (*(_BYTE *)(a3 + 28) & 0x3F) == 0x21 )
  {
    sub_140035CE0(&v15);
    if ( (*(_BYTE *)(a3 + 28) & 0x3F) == 0x21 )
    {
      v16 = a3;
      v7 = *(_QWORD *)(a3 + 8);
    }
    else
    {
      v7 = 0;
      v16 = 0;
    }
    v15 = v7;
    sub_140056970(&v15);
    v8 = (unsigned int)v19;
    result = sub_140040940(&v15, (unsigned int)v19);
    if ( (int)v8 > 0 )
    {
      do
      {
        sub_14002EA50((__int64)a2, &v19);
        if ( v19 == -2 )
        {
          CUtlBuffer::GetString(a2, v18, 40);
          UniqueIdFromString(v17, v18, 40);
          v10 = sub_14001FB70((__int64)off_14010A038, (__int64)v17);
        }
        else if ( v19 >= 0 && (v11 = *(_QWORD *)(*(_QWORD *)(a4 + 8) + 8LL * v19)) != 0 )
        {
          v10 = sub_14002A730(v11);
        }
        else
        {
          v10 = -1;
        }
        v14 = v10;
        result = sub_14003DFE0(&v15, &v14);
        --v8;
      }
      while ( v8 );
    }
  }
  else
  {
    result = (unsigned int)v19;
    if ( v19 > 0 )
    {
      v12 = (unsigned int)v19;
      do
      {
        sub_14002EA50((__int64)a2, &v19);
        result = v19;
        if ( v19 == -2 )
        {
          CUtlBuffer::GetString(a2, v18, 40);
          UniqueIdFromString(v17, v18, 40);
          result = sub_14001FB70((__int64)off_14010A038, (__int64)v17);
        }
        else if ( v19 >= 0 )
        {
          result = *(_QWORD *)(a4 + 8);
          v13 = *(_QWORD *)(result + 8LL * v19);
          if ( v13 )
            result = sub_14002A730(v13);
        }
        --v12;
      }
      while ( v12 );
    }
  }
  return result;
}

// ==== sub_1400774E0 @ 1400774e0 HIT
char __fastcall sub_1400774E0(
        __int64 a1,
        CUtlBuffer *a2,
        unsigned int a3,
        int a4,
        _QWORD *a5,
        __int64 a6,
        int a7,
        char a8)
{
  unsigned int v9; // esi
  CUtlBuffer *v10; // r14
  __int64 v11; // rbx
  int *v12; // rax
  __int64 v13; // r12
  int v14; // r13d
  __int64 v15; // rax
  int v16; // ecx
  _QWORD *v17; // r12
  char *v18; // rbx
  const char *v19; // rdi
  __int64 v20; // rax
  __int64 v21; // rcx
  __int64 v22; // rax
  __int64 v23; // rdx
  void *v24; // rdx
  __int64 v25; // rax
  __int64 v26; // rbx
  unsigned int v27; // edx
  __int64 v28; // rax
  int v29; // ecx
  __int64 v30; // r14
  int v31; // ebx
  int v32; // eax
  __int64 v33; // rdx
  int v34; // edi
  unsigned int v35; // eax
  __int64 v36; // rdx
  unsigned int v37; // eax
  __int64 v38; // rax
  __int64 v39; // rsi
  int v40; // ecx
  int v41; // ebx
  int v42; // eax
  __int64 v43; // rdx
  int v44; // edi
  _QWORD *v45; // rax
  __int64 v46; // rsi
  __int64 v47; // rbx
  __int64 v48; // r8
  bool v49; // al
  __int64 v50; // rbx
  __int64 v51; // rdi
  bool v52; // r14
  __int64 v53; // rsi
  __int64 v54; // rdi
  __int64 v55; // rbx
  bool v56; // zf
  int v58; // [rsp+40h] [rbp-C0h] BYREF
  _QWORD *v59; // [rsp+48h] [rbp-B8h]
  int v60; // [rsp+50h] [rbp-B0h]
  int v61; // [rsp+54h] [rbp-ACh]
  _WORD v62[2]; // [rsp+58h] [rbp-A8h] BYREF
  __int16 v63; // [rsp+5Ch] [rbp-A4h] BYREF
  _WORD v64[2]; // [rsp+60h] [rbp-A0h] BYREF
  int v65; // [rsp+64h] [rbp-9Ch] BYREF
  int i; // [rsp+68h] [rbp-98h]
  _BYTE v67[16]; // [rsp+70h] [rbp-90h] BYREF
  int v68; // [rsp+80h] [rbp-80h] BYREF
  int v69; // [rsp+84h] [rbp-7Ch] BYREF
  int v70; // [rsp+88h] [rbp-78h] BYREF
  int v71; // [rsp+8Ch] [rbp-74h] BYREF
  int v72; // [rsp+90h] [rbp-70h] BYREF
  __int64 v73; // [rsp+98h] [rbp-68h] BYREF
  int v74; // [rsp+A0h] [rbp-60h] BYREF
  __int64 v75; // [rsp+A8h] [rbp-58h]
  __int64 v76; // [rsp+B0h] [rbp-50h]
  __int64 (__fastcall *v77)(); // [rsp+B8h] [rbp-48h]
  __int64 (__fastcall *v78)(); // [rsp+C0h] [rbp-40h]
  char v79; // [rsp+C8h] [rbp-38h]
  int v80; // [rsp+CCh] [rbp-34h]
  __int64 v81; // [rsp+D0h] [rbp-30h] BYREF
  __int64 v82; // [rsp+D8h] [rbp-28h] BYREF
  _QWORD v83[2]; // [rsp+E0h] [rbp-20h] BYREF
  char v84[512]; // [rsp+F0h] [rbp-10h] BYREF
  char v85[512]; // [rsp+2F0h] [rbp+1F0h] BYREF
  char v86[2056]; // [rsp+4F0h] [rbp+3F0h] BYREF

  v9 = a3;
  v10 = a2;
  v11 = a1;
  *a5 = 0;
  *(_BYTE *)(a1 + 12) = 0;
  if ( a8 )
  {
    v12 = (int *)CUtlBuffer::PeekGet(a2, 4, 0);
    if ( !v12 )
      return (char)v12;
    if ( *v12 > 1 )
    {
      Warning(
        "CDmSerializerBinary::UnserializeElements: recoverable error reading file without a prefix element count. Continuing...\n");
      LOBYTE(v12) = 1;
      return (char)v12;
    }
  }
  sub_14002EA50((__int64)v10, &v65);
  v13 = v65;
  if ( !v65 )
  {
    LOBYTE(v12) = 1;
    return (char)v12;
  }
  if ( v65 < 0 )
  {
    *(_BYTE *)(v11 + 12) = 1;
    LOBYTE(v12) = 0;
    return (char)v12;
  }
  v75 = 0;
  v77 = unknown_libname_1;
  v78 = sub_1400224B0;
  v76 = 0;
  v74 = 0;
  v79 = 0;
  v80 = 0;
  if ( a4 != 3 )
    (*(void (__fastcall **)(void *, int *))(*(_QWORD *)off_14010A040 + 952LL))(off_14010A040, &v74);
  memset(v84, 0, sizeof(v84));
  v14 = v13;
  v60 = v13;
  v61 = 0;
  CMemAllocSystemInitialize();
  v15 = (*(__int64 (__fastcall **)(_QWORD, __int64))(*g_pMemAlloc + 8LL))(g_pMemAlloc, 8 * v13);
  v16 = v65;
  v17 = (_QWORD *)v15;
  v59 = (_QWORD *)v15;
  v58 = 0;
  for ( i = 0; i < v65; ++i )
  {
    if ( *(_BYTE *)(v11 + 12) )
      goto LABEL_129;
    if ( a8 )
    {
      v18 = (char *)&unk_1400EB742;
      v19 = "$prefix_element$";
      CreateUniqueId(v67);
      goto LABEL_45;
    }
    if ( a6 )
    {
      if ( a7 < 5 )
      {
        sub_140073E30((__int64)v10, v62);
        v20 = v62[0];
      }
      else
      {
        sub_14002EA50((__int64)v10, &v68);
        v20 = v68;
        if ( v68 == -1 )
          goto LABEL_26;
        if ( v68 < 0 || v68 >= *(_DWORD *)(a6 + 28) )
        {
          *(_BYTE *)(v11 + 12) = 1;
          v19 = (const char *)&unk_1400EB742;
          goto LABEL_28;
        }
      }
      if ( (*(_DWORD *)(a6 + 12) & 0x7FFFFFFF) != 0 )
        v21 = *(_QWORD *)(a6 + 16);
      else
        v21 = 0;
      v19 = *(const char **)(32 * v20 + v21 + 24);
      if ( !v19 )
LABEL_26:
        v19 = (const char *)&unk_1400EB742;
    }
    else
    {
      CUtlBuffer::GetString(v10, v85, 512);
      v19 = v85;
    }
LABEL_28:
    if ( (unsigned int)(*(_DWORD *)(v11 + 8) - 6) <= 1 )
    {
      if ( !a6 )
      {
        CUtlBuffer::GetString(v10, v84, 512);
LABEL_43:
        CUtlBuffer::GetString(v10, v86, 2048);
        v18 = v86;
        goto LABEL_44;
      }
      if ( a7 < 5 )
      {
        sub_140073E30((__int64)v10, &v63);
        v22 = v63;
      }
      else
      {
        sub_14002EA50((__int64)v10, &v69);
        v22 = v69;
        if ( v69 == -1 )
          goto LABEL_40;
        if ( v69 < 0 || v69 >= *(_DWORD *)(a6 + 28) )
        {
          *(_BYTE *)(v11 + 12) = 1;
          goto LABEL_40;
        }
      }
      if ( (*(_DWORD *)(a6 + 12) & 0x7FFFFFFF) != 0 )
        v23 = *(_QWORD *)(a6 + 16);
      else
        v23 = 0;
      v24 = *(void **)(32 * v22 + v23 + 24);
      if ( !v24 )
LABEL_40:
        v24 = &unk_1400EB742;
      V_strncpy(v84, v24, 512);
      goto LABEL_48;
    }
    if ( !a6 )
      goto LABEL_43;
LABEL_48:
    if ( a7 < 4 )
      goto LABEL_43;
    if ( a7 < 5 )
    {
      sub_140073E30((__int64)v10, v64);
      v25 = v64[0];
LABEL_55:
      if ( (*(_DWORD *)(a6 + 12) & 0x7FFFFFFF) != 0 )
        v26 = *(_QWORD *)(a6 + 16);
      else
        v26 = 0;
      v18 = *(char **)(32 * v25 + v26 + 24);
      if ( v18 )
        goto LABEL_44;
LABEL_59:
      v18 = (char *)&unk_1400EB742;
      goto LABEL_44;
    }
    sub_14002EA50((__int64)v10, &v70);
    v25 = v70;
    if ( v70 == -1 )
      goto LABEL_59;
    if ( v70 >= 0 && v70 < *(_DWORD *)(a6 + 28) )
      goto LABEL_55;
    *(_BYTE *)(v11 + 12) = 1;
    v18 = (char *)&unk_1400EB742;
LABEL_44:
    CUtlBuffer::Get(v10, v67, 16);
LABEL_45:
    if ( a4 == 3 )
    {
      CreateUniqueId(v67);
LABEL_84:
      v37 = (*(__int64 (__fastcall **)(void *, const char *, char *, _QWORD, _BYTE *))(*(_QWORD *)off_14010A040 + 144LL))(
              off_14010A040,
              v19,
              v18,
              v9,
              v67);
      v36 = v37;
      if ( v37 == -1 )
      {
        Warning("Binary: Element uses unknown element type %s\n", v19);
        v36 = (*(unsigned int (__fastcall **)(void *, const char *, char *, _QWORD, _BYTE *))(*(_QWORD *)off_14010A040
                                                                                            + 144LL))(
                off_14010A040,
                "DmElement",
                v18,
                v9,
                v67);
      }
      goto LABEL_86;
    }
    if ( !sub_14001E7A0((__int64)&v74, (__int64)v67, &v71, &v72) )
      goto LABEL_84;
    if ( (v72 | (v71 << 16)) == 0xFFFFFFFF )
      goto LABEL_84;
    v27 = *(_DWORD *)(*(_QWORD *)(v75 + 8) + 4LL * (unsigned __int16)v72);
    if ( v27 == -1 )
      goto LABEL_84;
    switch ( a4 )
    {
      case 0:
        v28 = (*(__int64 (__fastcall **)(void *))(*(_QWORD *)off_14010A040 + 168LL))(off_14010A040);
        v29 = v58;
        v30 = v28;
        if ( v58 == v14 && (v61 & 0x40000000) == 0 )
        {
          if ( v14 == 0x7FFFFFFF )
            UtlVectorMemory_FailedAllocation(0x7FFFFFFF, 1);
          v31 = v14 + 1;
          v32 = UtlVectorMemory_CalcNewAllocationCount((unsigned int)v14, v61 & 0x3FFFFFFF, (unsigned int)(v14 + 1), 8);
          v34 = v32;
          if ( v32 < v14 + 1 )
          {
            if ( v32 || v31 > -1 )
            {
              do
              {
                v33 = (unsigned int)((v34 + v31) >> 31);
                v34 = (v34 + v31) / 2;
              }
              while ( v34 < v31 );
            }
            else
            {
              v34 = -1;
            }
          }
          LOBYTE(v33) = (v61 & 0xC0000000) == 0;
          v17 = (_QWORD *)UtlVectorMemory_Alloc(v17, v33, 8LL * v34, 8LL * v14);
          v59 = v17;
          if ( (v61 & 0xC0000000) != 0 )
            v61 &= 0x3FFFFFFFu;
          v29 = v58;
          v14 = v34;
          v60 = v34;
        }
        v17[v58] = v30;
        v58 = v29 + 1;
        goto LABEL_104;
      case 1:
        sub_14001D720((__int64)off_14010A038, v27, 1);
        break;
      case 2:
        CreateUniqueId(v67);
        break;
      default:
        goto LABEL_84;
    }
    v35 = (*(__int64 (__fastcall **)(void *, const char *, char *, _QWORD, _BYTE *))(*(_QWORD *)off_14010A040 + 144LL))(
            off_14010A040,
            v19,
            v18,
            v9,
            v67);
    v36 = v35;
    if ( v35 == -1 )
    {
      Warning("Binary: Element uses unknown element type %s\n", v19);
      v36 = (*(unsigned int (__fastcall **)(void *, const char *, char *, _QWORD, _BYTE *))(*(_QWORD *)off_14010A040
                                                                                          + 144LL))(
              off_14010A040,
              "DmElement",
              v18,
              v9,
              v67);
    }
    if ( (_DWORD)v36 == -1 )
      goto LABEL_84;
LABEL_86:
    v38 = (*(__int64 (__fastcall **)(void *, __int64))(*(_QWORD *)off_14010A040 + 168LL))(off_14010A040, v36);
    v39 = v38;
    if ( v38 )
    {
      sub_140029CF0(v38);
      v40 = v58;
      if ( v58 == v14 && (v61 & 0x40000000) == 0 )
      {
        if ( v14 == 0x7FFFFFFF )
          UtlVectorMemory_FailedAllocation(0x7FFFFFFF, 1);
        v41 = v14 + 1;
        v42 = UtlVectorMemory_CalcNewAllocationCount((unsigned int)v14, v61 & 0x3FFFFFFF, (unsigned int)(v14 + 1), 8);
        v44 = v42;
        if ( v42 < v14 + 1 )
        {
          if ( v42 || v41 > -1 )
          {
            do
            {
              v43 = (unsigned int)((v44 + v41) >> 31);
              v44 = (v44 + v41) / 2;
            }
            while ( v44 < v41 );
          }
          else
          {
            v44 = -1;
          }
        }
        LOBYTE(v43) = (v61 & 0xC0000000) == 0;
        v17 = (_QWORD *)UtlVectorMemory_Alloc(v17, v43, 8LL * v44, 8LL * v14);
        v59 = v17;
        if ( (v61 & 0xC0000000) != 0 )
          v61 &= 0x3FFFFFFFu;
        v40 = v58;
        v14 = v44;
        v60 = v44;
      }
      v17[v58] = v39;
      v58 = v40 + 1;
      if ( v84[0] )
      {
        (*(void (__fastcall **)(void *, _QWORD *, char *))(*(_QWORD *)off_14010A040 + 424LL))(off_14010A040, v83, v84);
        (*(void (__fastcall **)(void *, __int64 *, const char *))(*(_QWORD *)off_14010A040 + 424LL))(
          off_14010A040,
          &v73,
          "_linked_type_");
        v81 = v73;
        v45 = sub_140029E80(v39, &v81);
        if ( v45 || (v82 = v73, (v45 = sub_140029AA0(v39, &v82, 5u)) != nullptr) )
          sub_140032480((__int64)v45, v83);
        v84[0] = 0;
      }
LABEL_104:
      v10 = a2;
    }
    v16 = v65;
    v11 = a1;
    v9 = a3;
  }
  v46 = v16;
  *a5 = *v17;
  if ( v16 <= 0 )
  {
LABEL_116:
    sub_140027AC0((__int64)off_14010A050);
    v52 = *((_BYTE *)v10 + 24) == 0;
  }
  else
  {
    v47 = 0;
    while ( 1 )
    {
      v48 = 0;
      if ( *(_DWORD *)(v17[v47] + 88LL) == a3 )
        v48 = v17[v47];
      v49 = sub_140076BA0(a1, (__int64)v10, v48, (__int64)&v58, a6, a7, a8);
      v17 = v59;
      if ( !v49 )
        break;
      if ( ++v47 >= v46 )
      {
        v50 = 0;
        do
        {
          v51 = v17[v50];
          if ( *(_DWORD *)(v51 + 88) == a3 )
          {
            sub_140029D00(v17[v50]);
            sub_14002A1B0(v51);
          }
          ++v50;
        }
        while ( v50 < v46 );
        goto LABEL_116;
      }
    }
LABEL_129:
    v52 = 0;
  }
  if ( (v61 & 0xC0000000) == 0 && v17 )
    (*(void (__fastcall **)(_QWORD, _QWORD *))(*g_pMemAlloc + 24LL))(g_pMemAlloc, v17);
  v53 = v74;
  if ( v74 > 0 )
  {
    v54 = 0;
    do
    {
      v55 = v54 + v75;
      v56 = (*(_DWORD *)(v54 + v75 + 20) & 0xC0000000) == 0;
      *(_DWORD *)(v54 + v75) = 0;
      if ( v56 )
      {
        if ( *(_QWORD *)(v55 + 8) )
        {
          (*(void (__fastcall **)(_QWORD))(*g_pMemAlloc + 24LL))(g_pMemAlloc);
          *(_QWORD *)(v55 + 8) = 0;
        }
        *(_DWORD *)(v55 + 16) = 0;
      }
      v54 += 24;
      --v53;
    }
    while ( v53 );
  }
  sub_14001B0E0((__int64)&v74);
  LOBYTE(v12) = v52;
  return (char)v12;
}

// ==== sub_14007AA30 @ 14007aa30 
__int64 __fastcall sub_14007AA30(__int64 a1, __int64 a2, __int64 a3)
{
  __int64 result; // rax
  __int64 v7; // r9
  int v8; // ecx
  __int64 v9; // r8
  _DWORD *v10; // rdx
  __int64 v11; // rbp
  __int64 v12; // rcx
  __int64 v13; // rcx
  int v14; // esi
  int v15; // eax
  __int64 v16; // rdx
  int v17; // edi
  int v18; // eax
  __int64 v19; // rcx

  result = sub_14002A730(*(_QWORD *)(a2 + 16));
  v7 = *(int *)(a1 + 72);
  v8 = 0;
  if ( (int)v7 <= 0 )
    goto LABEL_7;
  v9 = 0;
  v10 = (_DWORD *)(*(_QWORD *)(a1 + 80) + 4LL);
  while ( *v10 != (_DWORD)result )
  {
    ++v8;
    ++v9;
    v10 += 3;
    if ( v9 >= v7 )
      goto LABEL_7;
  }
  if ( v8 == -1 )
  {
LABEL_7:
    v11 = *(int *)(a1 + 24);
    if ( (_DWORD)v11 == *(_DWORD *)(a1 + 40) && (*(_DWORD *)(a1 + 44) & 0x40000000) == 0 )
    {
      v12 = *(unsigned int *)(a1 + 40);
      if ( (_DWORD)v12 == 0x7FFFFFFF )
        UtlVectorMemory_FailedAllocation(v12, 1);
      v13 = *(unsigned int *)(a1 + 40);
      v14 = v13 + 1;
      v15 = UtlVectorMemory_CalcNewAllocationCount(v13, *(_DWORD *)(a1 + 44) & 0x3FFFFFFF, (unsigned int)(v13 + 1), 32);
      v17 = v15;
      if ( v15 < v14 )
      {
        if ( v15 || v14 > -1 )
        {
          do
          {
            v16 = (unsigned int)((v17 + v14) >> 31);
            v17 = (v17 + v14) / 2;
          }
          while ( v17 < v14 );
        }
        else
        {
          v17 = -1;
        }
      }
      LOBYTE(v16) = (*(_DWORD *)(a1 + 44) & 0xC0000000) == 0;
      *(_QWORD *)(a1 + 32) = UtlVectorMemory_Alloc(*(_QWORD *)(a1 + 32), v16, 32LL * v17, 32LL * *(int *)(a1 + 40));
      v18 = *(_DWORD *)(a1 + 44);
      if ( (v18 & 0xC0000000) != 0 )
        *(_DWORD *)(a1 + 44) = v18 & 0x3FFFFFFF;
      *(_DWORD *)(a1 + 40) = v17;
    }
    ++*(_DWORD *)(a1 + 24);
    v19 = 32 * v11;
    *(_DWORD *)(*(_QWORD *)(a1 + 32) + v19 + 8) = 1;
    *(_QWORD *)(v19 + *(_QWORD *)(a1 + 32)) = a2;
    return CopyUniqueId(a3, 32 * v11 + *(_QWORD *)(a1 + 32) + 12LL);
  }
  return result;
}

// ==== sub_14007B8F0 @ 14007b8f0 
__int64 __fastcall sub_14007B8F0(__int64 a1, int a2)
{
  if ( a2 == -1 )
    return 0;
  else
    return (*(__int64 (__fastcall **)(void *, _QWORD))(*(_QWORD *)off_14010A040 + 168LL))(
             off_14010A040,
             *(unsigned int *)(*(_QWORD *)(a1 + 8) + 4LL * a2));
}

// ==== sub_14007C5C0 @ 14007c5c0 
__int64 __fastcall sub_14007C5C0(int *a1, __int64 a2)
{
  int v3; // r14d
  __int64 v4; // rbp
  __int64 v5; // rcx
  __int64 v6; // rcx
  int v7; // esi
  int v8; // eax
  __int64 v9; // rdx
  int v10; // ebx
  int v11; // eax

  if ( a2 )
    v3 = sub_14002A730(a2);
  else
    v3 = -1;
  v4 = *a1;
  if ( (_DWORD)v4 == a1[4] && (a1[5] & 0x40000000) == 0 )
  {
    v5 = (unsigned int)a1[4];
    if ( (_DWORD)v5 == 0x7FFFFFFF )
      UtlVectorMemory_FailedAllocation(v5, 1);
    v6 = (unsigned int)a1[4];
    v7 = v6 + 1;
    v8 = UtlVectorMemory_CalcNewAllocationCount(v6, a1[5] & 0x3FFFFFFF, (unsigned int)(v6 + 1), 4);
    v10 = v8;
    if ( v8 < v7 )
    {
      if ( v8 || v7 > -1 )
      {
        do
        {
          v9 = (unsigned int)((v10 + v7) >> 31);
          v10 = (v10 + v7) / 2;
        }
        while ( v10 < v7 );
      }
      else
      {
        v10 = -1;
      }
    }
    LOBYTE(v9) = (a1[5] & 0xC0000000) == 0;
    *((_QWORD *)a1 + 1) = UtlVectorMemory_Alloc(*((_QWORD *)a1 + 1), v9, 4LL * v10, 4LL * a1[4]);
    v11 = a1[5];
    if ( (v11 & 0xC0000000) != 0 )
      a1[5] = v11 & 0x3FFFFFFF;
    a1[4] = v10;
  }
  ++*a1;
  *(_DWORD *)(*((_QWORD *)a1 + 1) + 4 * v4) = v3;
  return (unsigned int)v4;
}

// ==== sub_14007DE50 @ 14007de50 
__int64 __fastcall sub_14007DE50(int *a1, int a2, __int64 a3, int a4)
{
  unsigned int v8; // edi
  __int64 v9; // rax
  __int64 v10; // r14
  unsigned int v12; // eax
  __int64 v13; // r8
  unsigned int v14; // r9d
  int v15; // ecx
  _DWORD *v16; // rax
  __int64 v17; // rdx
  int v18; // eax
  __int64 v19; // r14
  int v20; // r12d
  __int64 v21; // rcx
  __int64 v22; // rcx
  int v23; // ebp
  int v24; // eax
  __int64 v25; // rdx
  int v26; // esi
  int v27; // eax
  __int64 v28; // rcx
  int i; // eax
  int j; // eax
  unsigned int v31; // eax
  unsigned int v32; // r10d
  int v33; // ecx
  __int64 v34; // rax
  _DWORD *v35; // rdx
  __int64 v36; // r8
  _BYTE v37[16]; // [rsp+20h] [rbp-38h] BYREF
  _BYTE v38[40]; // [rsp+30h] [rbp-28h] BYREF

  v8 = *(_DWORD *)(*((_QWORD *)a1 + 1) + 4LL * a2);
  v9 = (*(__int64 (__fastcall **)(void *, _QWORD))(*(_QWORD *)off_14010A040 + 168LL))(off_14010A040, v8);
  if ( !v9 )
    return 0xFFFFFFFFLL;
  v10 = v9 + 8;
  if ( a4 == 3 )
  {
LABEL_3:
    CopyUniqueId(a3, v37);
    CopyUniqueId(v10, v38);
    sub_14007C430(a1 + 24, v37);
    return v8;
  }
  v12 = sub_14001CB90(off_14010A038, v8, v9 + 8, a3);
  v14 = v12;
  if ( v12 != -1 )
  {
    if ( v12 != v8 )
    {
      v15 = 0;
      if ( *a1 > 0 )
      {
        v16 = *((_DWORD **)a1 + 1);
        v17 = 0;
        while ( *v16 != v8 )
        {
          ++v15;
          ++v17;
          ++v16;
          if ( v17 >= *a1 )
            return v14;
        }
        if ( v15 != -1 )
          *(_DWORD *)(*((_QWORD *)a1 + 1) + 4LL * v15) = v14;
      }
    }
    return v14;
  }
  if ( !a4 )
  {
    v18 = (*(__int64 (__fastcall **)(void *, __int64, __int64, _QWORD))(*(_QWORD *)off_14010A040 + 944LL))(
            off_14010A040,
            a3,
            v13,
            v12);
    v19 = a1[18];
    v20 = v18;
    if ( (_DWORD)v19 == a1[22] && (a1[23] & 0x40000000) == 0 )
    {
      v21 = (unsigned int)a1[22];
      if ( (_DWORD)v21 == 0x7FFFFFFF )
        UtlVectorMemory_FailedAllocation(v21, 1);
      v22 = (unsigned int)a1[22];
      v23 = v22 + 1;
      v24 = UtlVectorMemory_CalcNewAllocationCount(v22, a1[23] & 0x3FFFFFFF, (unsigned int)(v22 + 1), 12);
      v26 = v24;
      if ( v24 < v23 )
      {
        if ( v24 || v23 > -1 )
        {
          do
          {
            v25 = (unsigned int)((v26 + v23) >> 31);
            v26 = (v26 + v23) / 2;
          }
          while ( v26 < v23 );
        }
        else
        {
          v26 = -1;
        }
      }
      LOBYTE(v25) = (a1[23] & 0xC0000000) == 0;
      *((_QWORD *)a1 + 10) = UtlVectorMemory_Alloc(*((_QWORD *)a1 + 10), v25, 12LL * v26, 12LL * a1[22]);
      v27 = a1[23];
      if ( (v27 & 0xC0000000) != 0 )
        a1[23] = v27 & 0x3FFFFFFF;
      a1[22] = v26;
    }
    ++a1[18];
    v28 = 3 * v19;
    *(_DWORD *)(*((_QWORD *)a1 + 10) + 4 * v28) = a2;
    *(_DWORD *)(*((_QWORD *)a1 + 10) + 4 * v28 + 4) = v8;
    *(_DWORD *)(*((_QWORD *)a1 + 10) + 4 * v28 + 8) = v20;
    for ( i = a1[6]; i > 0; a1[6] = i )
    {
      if ( (unsigned int)sub_14002A730(*(_QWORD *)(*(_QWORD *)(32LL * (unsigned int)i + *((_QWORD *)a1 + 4) - 32) + 16LL)) != v8 )
        break;
      i = a1[6] - 1;
    }
    for ( j = a1[12]; j > 0; a1[12] = j )
    {
      if ( (unsigned int)sub_14002A730(*(_QWORD *)(*(_QWORD *)(32LL * (unsigned int)j + *((_QWORD *)a1 + 7) - 32) + 16LL)) != v8 )
        break;
      j = a1[12] - 1;
    }
    return 0xFFFFFFFFLL;
  }
  if ( a4 != 1 )
  {
    if ( a4 == 2 )
      goto LABEL_3;
    return 0xFFFFFFFFLL;
  }
  v31 = (*(__int64 (__fastcall **)(void *, __int64, __int64, _QWORD))(*(_QWORD *)off_14010A040 + 944LL))(
          off_14010A040,
          a3,
          v13,
          v12);
  if ( v31 == -1 )
    return 0xFFFFFFFFLL;
  sub_14001D720((__int64)off_14010A038, v31, 1);
  v32 = sub_14001CB90(off_14010A038, v8, v10, a3);
  v33 = 0;
  v34 = *a1;
  if ( (int)v34 > 0 )
  {
    v35 = *((_DWORD **)a1 + 1);
    v36 = 0;
    while ( *v35 != v8 )
    {
      ++v33;
      ++v36;
      ++v35;
      if ( v36 >= v34 )
        return v32;
    }
    if ( v33 != -1 )
      *(_DWORD *)(*((_QWORD *)a1 + 1) + 4LL * v33) = v32;
  }
  return v32;
}

// ==== sub_1400BABA0 @ 1400baba0 
char __fastcall sub_1400BABA0(CUtlBuffer *a1, CUtlString *a2)
{
  int v4; // eax
  int v5; // edi
  char *v6; // rax

  v4 = CUtlBuffer::PeekDelimitedStringLength(a1, (struct CUtlCharConversion *)qword_14011ACA0, 1);
  v5 = v4;
  if ( v4 )
  {
    CUtlString::SetLength(a2, v4 - 1);
    v6 = CUtlString::GetForModify(a2);
    CUtlBuffer::GetDelimitedString(a1, (struct CUtlCharConversion *)qword_14011ACA0, v6, v5);
    LOBYTE(v4) = *((_BYTE *)a1 + 24) == 0;
  }
  return v4;
}

// ==== _Init_thread_footer @ 1400c06d8 
void __fastcall Init_thread_footer(_DWORD *a1)
{
  __int64 v2; // rdx

  AcquireSRWLockExclusive(&SRWLock);
  v2 = (unsigned int)TlsIndex;
  *a1 = ++dword_14010BFB0;
  *(_DWORD *)(*((_QWORD *)NtCurrentTeb()->ThreadLocalStoragePointer + v2) + 56LL) = dword_14010BFB0;
  ReleaseSRWLockExclusive(&SRWLock);
  WakeAllConditionVariable(&ConditionVariable);
}

// ==== _Init_thread_header @ 1400c0744 
void __fastcall Init_thread_header(_DWORD *a1)
{
  AcquireSRWLockExclusive(&SRWLock);
  while ( 1 )
  {
    if ( !*a1 )
    {
      *a1 = -1;
      goto LABEL_7;
    }
    if ( *a1 != -1 )
      break;
    SleepConditionVariableSRW(&ConditionVariable, &SRWLock, 0xFFFFFFFF, 0);
  }
  *(_DWORD *)(*((_QWORD *)NtCurrentTeb()->ThreadLocalStoragePointer + (unsigned int)TlsIndex) + 56LL) = dword_14010BFB0;
LABEL_7:
  ReleaseSRWLockExclusive(&SRWLock);
}

// ==== __alloca_probe @ 1400c0cb0 
unsigned __int64 __fastcall _alloca_probe()
{
  unsigned __int64 result; // rax
  char *v1; // r10
  char *StackLimit; // r11
  char v3; // [rsp+18h] [rbp+8h] BYREF

  v1 = &v3 - result;
  if ( (unsigned __int64)&v3 < result )
    v1 = nullptr;
  StackLimit = (char *)NtCurrentTeb()->NtTib.StackLimit;
  if ( v1 < StackLimit )
  {
    LOWORD(v1) = (unsigned __int16)v1 & 0xF000;
    do
    {
      StackLimit -= 4096;
      *StackLimit = 0;
    }
    while ( v1 != StackLimit );
  }
  return result;
}

// ==== strchr @ 1400c1aa0 
char *__cdecl strchr(const char *Str, int Val)
{
  __m128i *v2; // r8
  unsigned int v3; // r10d
  char *v4; // r9
  __m128i v5; // xmm2
  __int64 v6; // rdx
  char *v7; // rdx

  v2 = (__m128i *)((unsigned __int64)Str & 0xFFFFFFFFFFFFFFF0uLL);
  v3 = (unsigned __int8)Val | ((unsigned __int8)Val << 8);
  v4 = nullptr;
  v5 = _mm_shuffle_epi32(_mm_shufflelo_epi16(_mm_cvtsi32_si128(v3), 0), 0);
  for ( LODWORD(v6) = (-1 << ((unsigned __int8)Str & 0xF))
                    & _mm_movemask_epi8((__m128i)_mm_or_ps(
                                                   (__m128)_mm_cmpeq_epi8(
                                                             v5,
                                                             *(__m128i *)((unsigned __int64)Str & 0xFFFFFFFFFFFFFFF0uLL)),
                                                   (__m128)_mm_cmpeq_epi8(
                                                             (__m128i)0LL,
                                                             *(__m128i *)((unsigned __int64)Str & 0xFFFFFFFFFFFFFFF0uLL))));
        !(_DWORD)v6;
        LODWORD(v6) = _mm_movemask_epi8((__m128i)_mm_or_ps(
                                                   (__m128)_mm_cmpeq_epi8(v5, *v2),
                                                   (__m128)_mm_cmpeq_epi8((__m128i)0LL, *v2))) )
  {
    ++v2;
  }
  _BitScanForward((unsigned int *)&v6, v6);
  v7 = &v2->m128i_i8[v6];
  if ( *v7 == (_BYTE)v3 )
    return v7;
  return v4;
}

// ==== strcmp @ 1400c6c40 
int __cdecl strcmp(const char *Str1, const char *Str2)
{
  signed __int64 v2; // rdx
  unsigned __int8 v3; // al
  __int64 v4; // rax
  __int64 v5; // rax

  v2 = Str2 - Str1;
  if ( ((unsigned __int8)Str1 & 7) != 0 )
  {
comp_head_loop_begin:
    while ( 1 )
    {
      v3 = *Str1;
      if ( *Str1 != Str1[v2] )
        return -(__int64)(v3 < (unsigned int)Str1[v2]) | 1;
      ++Str1;
      if ( !v3 )
        goto return_equal;
      if ( ((unsigned __int8)Str1 & 7) == 0 )
        goto _qword_loop_begin;
    }
  }
  else
  {
    do
    {
_qword_loop_begin:
      if ( (((_WORD)v2 + (_WORD)Str1) & 0xFFFu) > 0xFF8 )
        goto comp_head_loop_begin;
      v4 = *(_QWORD *)Str1;
      if ( *(_QWORD *)Str1 != *(_QWORD *)&Str1[v2] )
        goto comp_head_loop_begin;
      Str1 += 8;
    }
    while ( ((v4 - 0x101010101010101LL) & ~v4 & 0x8080808080808080uLL) == 0 );
return_equal:
    LODWORD(v5) = 0;
  }
  return v5;
}

// ==== memset @ 1400d15b0 
void *__cdecl memset(void *a1, int Val, size_t Size)
{
  void *result; // rax
  __int64 v6; // r11
  char *v8; // rcx
  __m128i v9; // xmm0
  __int64 v11; // r9
  __int64 v16; // r9
  __m128i *v17; // rcx
  unsigned __int64 v18; // r8
  unsigned __int64 v19; // r9

  result = a1;
  v6 = 0x101010101010101LL * (unsigned __int8)Val;
  v8 = (char *)a1 + Size;
  switch ( Size )
  {
    case 0uLL:
      return result;
    case 1uLL:
      goto LABEL_5;
    case 2uLL:
      goto LABEL_8;
    case 3uLL:
      goto LABEL_4;
    case 4uLL:
      goto LABEL_12;
    case 5uLL:
      goto LABEL_10;
    case 6uLL:
      goto LABEL_7;
    case 7uLL:
      goto LABEL_3;
    case 8uLL:
      *((_QWORD *)v8 - 1) = v6;
      return result;
    case 9uLL:
      *(_QWORD *)(v8 - 9) = v6;
      *(v8 - 1) = Val;
      return result;
    case 0xAuLL:
      *(_QWORD *)(v8 - 10) = v6;
      *((_WORD *)v8 - 1) = v6;
      return result;
    case 0xBuLL:
      *(_QWORD *)(v8 - 11) = v6;
      *(_WORD *)(v8 - 3) = v6;
      *(v8 - 1) = Val;
      return result;
    case 0xCuLL:
      *(_QWORD *)(v8 - 12) = v6;
LABEL_12:
      *((_DWORD *)v8 - 1) = v6;
      return result;
    case 0xDuLL:
      *(_QWORD *)(v8 - 13) = v6;
LABEL_10:
      *(_DWORD *)(v8 - 5) = v6;
      *(v8 - 1) = Val;
      return result;
    case 0xEuLL:
      *(_QWORD *)(v8 - 14) = v6;
LABEL_7:
      *(_DWORD *)(v8 - 6) = v6;
LABEL_8:
      *((_WORD *)v8 - 1) = v6;
      return result;
    case 0xFuLL:
      *(_QWORD *)(v8 - 15) = v6;
LABEL_3:
      *(_DWORD *)(v8 - 7) = v6;
LABEL_4:
      *(_WORD *)(v8 - 3) = v6;
LABEL_5:
      *(v8 - 1) = Val;
      return result;
    default:
      v9 = _mm_unpacklo_epi64((__m128i)(unsigned __int64)v6, (__m128i)(unsigned __int64)v6);
      if ( Size <= 0x20 )
      {
        *(__m128i *)a1 = v9;
        *(__m128i *)((char *)a1 + Size - 16) = v9;
        return result;
      }
      if ( (unsigned int)dword_14010BFD0 < 3 )
      {
        if ( Size <= qword_14010BFD8 || (dword_14011B0E8 & 2) == 0 )
        {
          v16 = ((unsigned __int8)a1 & 0xF) - 16LL;
          v17 = (__m128i *)((char *)a1 - v16);
          v18 = v16 + Size;
          if ( v18 > 0x80 )
          {
            do
            {
              *v17 = v9;
              v17[1] = v9;
              v17[2] = v9;
              v17[3] = v9;
              v17[4] = v9;
              v17[5] = v9;
              v17[6] = v9;
              v17[7] = v9;
              v17 += 8;
              v18 -= 128LL;
            }
            while ( v18 >= 0x80 );
          }
          v19 = (v18 + 15) & 0xFFFFFFFFFFFFFFF0uLL;
          switch ( v19 >> 4 )
          {
            case 0uLL:
              goto LABEL_60;
            case 1uLL:
              goto LABEL_59;
            case 2uLL:
              goto LABEL_58;
            case 3uLL:
              goto LABEL_57;
            case 4uLL:
              goto LABEL_56;
            case 5uLL:
              goto LABEL_55;
            case 6uLL:
              goto LABEL_54;
            case 7uLL:
              goto LABEL_53;
            case 8uLL:
              *(__m128i *)((char *)v17 + v19 - 128) = v9;
LABEL_53:
              *(__m128i *)((char *)v17 + v19 - 112) = v9;
LABEL_54:
              *(__m128i *)((char *)v17 + v19 - 96) = v9;
LABEL_55:
              *(__m128i *)((char *)v17 + v19 - 80) = v9;
LABEL_56:
              *(__m128i *)((char *)v17 + v19 - 64) = v9;
LABEL_57:
              *(__m128i *)((char *)v17 + v19 - 48) = v9;
LABEL_58:
              *(__m128i *)((char *)v17 + v19 - 32) = v9;
LABEL_59:
              *(__m128i *)((char *)v17 + v18 - 16) = v9;
LABEL_60:
              *(__m128i *)result = v9;
              break;
          }
          return result;
        }
        return memset_repstos(a1, (unsigned __int8)Val, Size, a1);
      }
      if ( Size > qword_14010BFD8 && Size <= qword_14010BFE0 && (dword_14011B0E8 & 2) != 0 )
        return memset_repstos(a1, (unsigned __int8)Val, Size, a1);
      __asm { vinsertf128 ymm0, ymm0, xmm0, 1 }
      v11 = ((unsigned __int8)a1 & 0x1F) - 32LL;
      _RCX = (char *)a1 - v11;
      _R8 = v11 + Size;
      if ( _R8 <= 0x100 )
        goto LABEL_26;
      if ( _R8 <= qword_14010BFE0 )
      {
        do
        {
          __asm
          {
            vmovdqa ymmword ptr [rcx], ymm0
            vmovdqa ymmword ptr [rcx+20h], ymm0
            vmovdqa ymmword ptr [rcx+40h], ymm0
            vmovdqa ymmword ptr [rcx+60h], ymm0
            vmovdqa ymmword ptr [rcx+80h], ymm0
            vmovdqa ymmword ptr [rcx+0A0h], ymm0
            vmovdqa ymmword ptr [rcx+0C0h], ymm0
            vmovdqa ymmword ptr [rcx+0E0h], ymm0
          }
          _RCX += 256;
          _R8 -= 256LL;
        }
        while ( _R8 >= 0x100 );
LABEL_26:
        _R9 = (_R8 + 31) & 0xFFFFFFFFFFFFFFE0uLL;
        switch ( _R9 >> 5 )
        {
          case 0uLL:
            goto LABEL_35;
          case 1uLL:
            goto LABEL_34;
          case 2uLL:
            goto LABEL_33;
          case 3uLL:
            goto LABEL_32;
          case 4uLL:
            goto LABEL_31;
          case 5uLL:
            goto LABEL_30;
          case 6uLL:
            goto LABEL_29;
          case 7uLL:
            goto LABEL_28;
          case 8uLL:
            __asm { vmovdqu ymmword ptr [rcx+r9-100h], ymm0; jumptable 00000001400D1744 case 8 }
LABEL_28:
            __asm { vmovdqu ymmword ptr [rcx+r9-0E0h], ymm0; jumptable 00000001400D1744 case 7 }
LABEL_29:
            __asm { vmovdqu ymmword ptr [rcx+r9-0C0h], ymm0; jumptable 00000001400D1744 case 6 }
LABEL_30:
            __asm { vmovdqu ymmword ptr [rcx+r9-0A0h], ymm0; jumptable 00000001400D1744 case 5 }
LABEL_31:
            __asm { vmovdqu ymmword ptr [rcx+r9-80h], ymm0; jumptable 00000001400D1744 case 4 }
LABEL_32:
            __asm { vmovdqu ymmword ptr [rcx+r9-60h], ymm0; jumptable 00000001400D1744 case 3 }
LABEL_33:
            __asm { vmovdqu ymmword ptr [rcx+r9-40h], ymm0; jumptable 00000001400D1744 case 2 }
LABEL_34:
            __asm { vmovdqu ymmword ptr [rcx+r8-20h], ymm0; jumptable 00000001400D1744 case 1 }
LABEL_35:
            __asm
            {
              vmovdqu ymmword ptr [rax], ymm0; jumptable 00000001400D1744 case 0
              vzeroupper
            }
            break;
        }
        return result;
      }
      do
      {
        __asm
        {
          vmovntdq ymmword ptr [rcx], ymm0
          vmovntdq ymmword ptr [rcx+20h], ymm0
          vmovntdq ymmword ptr [rcx+40h], ymm0
          vmovntdq ymmword ptr [rcx+60h], ymm0
          vmovntdq ymmword ptr [rcx+80h], ymm0
          vmovntdq ymmword ptr [rcx+0A0h], ymm0
          vmovntdq ymmword ptr [rcx+0C0h], ymm0
          vmovntdq ymmword ptr [rcx+0E0h], ymm0
        }
        _RCX += 256;
        _R8 -= 256LL;
      }
      while ( _R8 >= 0x100 );
      _R9 = (_R8 + 31) & 0xFFFFFFFFFFFFFFE0uLL;
      switch ( _R9 >> 5 )
      {
        case 0uLL:
          goto LABEL_46;
        case 1uLL:
          goto LABEL_45;
        case 2uLL:
          goto LABEL_44;
        case 3uLL:
          goto LABEL_43;
        case 4uLL:
          goto LABEL_42;
        case 5uLL:
          goto LABEL_41;
        case 6uLL:
          goto LABEL_40;
        case 7uLL:
          goto LABEL_39;
        case 8uLL:
          __asm { vmovntdq ymmword ptr [rcx+r9-100h], ymm0; jumptable 00000001400D1804 case 8 }
LABEL_39:
          __asm { vmovntdq ymmword ptr [rcx+r9-0E0h], ymm0; jumptable 00000001400D1804 case 7 }
LABEL_40:
          __asm { vmovntdq ymmword ptr [rcx+r9-0C0h], ymm0; jumptable 00000001400D1804 case 6 }
LABEL_41:
          __asm { vmovntdq ymmword ptr [rcx+r9-0A0h], ymm0; jumptable 00000001400D1804 case 5 }
LABEL_42:
          __asm { vmovntdq ymmword ptr [rcx+r9-80h], ymm0; jumptable 00000001400D1804 case 4 }
LABEL_43:
          __asm { vmovntdq ymmword ptr [rcx+r9-60h], ymm0; jumptable 00000001400D1804 case 3 }
LABEL_44:
          __asm { vmovntdq ymmword ptr [rcx+r9-40h], ymm0; jumptable 00000001400D1804 case 2 }
LABEL_45:
          __asm { vmovdqu ymmword ptr [rcx+r8-20h], ymm0; jumptable 00000001400D1804 case 1 }
LABEL_46:
          __asm { vmovdqu ymmword ptr [rax], ymm0; jumptable 00000001400D1804 case 0 }
          _mm_sfence();
          __asm { vzeroupper }
          break;
      }
      return result;
  }
}
