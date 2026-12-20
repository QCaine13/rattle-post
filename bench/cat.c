#include <unistd.h>
int main(void){ char b[4096]; for(;;){ ssize_t n=read(0,b,sizeof b); if(n<0) return 1; if(n==0) return 0; char*p=b; while(n>0){ ssize_t w=write(1,p,n); if(w<0) return 1; p+=w; n-=w; } } }
