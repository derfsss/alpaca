/* Feasibility test: a ReAction page with styled text, a picture, links and scrolling. */
#include <stdio.h>
#include <string.h>
#include <proto/exec.h>
#include <proto/dos.h>
#include <proto/intuition.h>
#include <proto/graphics.h>
#include <proto/diskfont.h>
#include <proto/window.h>
#include <proto/layout.h>
#include <proto/space.h>
#include <proto/scroller.h>
#include <proto/button.h>
#include <proto/layers.h>
#include <classes/window.h>
#include <gadgets/layout.h>
#include <gadgets/space.h>
#include <gadgets/scroller.h>
#include <gadgets/button.h>
#include <images/bevel.h>
#include <intuition/icclass.h>
#include <graphics/blitattr.h>
#include <graphics/rpattr.h>
#include "banner.h"
static const char ver[] __attribute__((used)) = "$VER: page 1.1 (26.12.2026)";
static const char *const doc[] = {"!","# Welcome to MyGame",
"This page shows **bold text**, *italic text* and a [link to the website](https://example.com/mygame) in one paragraph that wraps by itself when the window is made wider or narrower.",
"## What will be installed",
"- The game and its **required** libraries","- Music, if you choose it on the next page",
"## Licence",
"You can scroll this page with the bar on the right or the mouse wheel. Nothing is cut off, however long the text is.",
"This paragraph only makes the page longer. The installer draws it with the same code as all the others, so its length does not matter.",
"This paragraph only makes the page longer. The installer draws it with the same code as all the others, so its length does not matter.",
"This paragraph only makes the page longer. The installer draws it with the same code as all the others, so its length does not matter.",
"The end. [Report a problem](https://example.com/help)",NULL};
static struct TextFont *fb,*fh,*fs; static Object *win,*space,*scr; static struct Window *w;
static int top,total,vis; static struct {int x,y,w,h;const char*u;int n;} links[8]; static int nlinks;
static void run(struct RastPort*rp,const char*s,int n,int x,int y,int st,uint32 col){
  IGraphics->SetRPAttrs(rp,RPTAG_APenColor,col,TAG_DONE); IGraphics->SetDrMd(rp,JAM1);
  IGraphics->SetSoftStyle(rp,st,FSF_BOLD|FSF_ITALIC|FSF_UNDERLINED); IGraphics->Move(rp,x,y); IGraphics->Text(rp,s,n);}
static int layout(struct RastPort*rp,int W,int off){ /* draws everything at -off, returns the height */
  int y=8-off,st=0; nlinks=0;
  for(int i=0;doc[i];i++){ const char*s=doc[i]; struct TextFont*f=fb; uint32 base=0xFF202020; int ind=12;
    if(*s=='!'){ int bw=W-24<BW?W-24:BW;
      IGraphics->BltBitMapTags(BLITA_Source,banner,BLITA_SrcType,BLITT_ARGB32,BLITA_SrcBytesPerRow,BW*4,BLITA_Dest,rp,BLITA_DestType,BLITT_RASTPORT,BLITA_DestX,12,BLITA_DestY,y,BLITA_Width,bw,BLITA_Height,BH,BLITA_UseSrcAlpha,TRUE,TAG_DONE);
      y+=BH+10; continue; }
    if(!strncmp(s,"## ",3)){f=fs;s+=3;base=0xFF2A5A9A;} else if(!strncmp(s,"# ",2)){f=fh;s+=2;base=0xFF9A3A1A;}
    IGraphics->SetFont(rp,f);
    if(!strncmp(s,"- ",2)){ IGraphics->SetRPAttrs(rp,RPTAG_APenColor,0xFF9A3A1A,TAG_DONE); IGraphics->RectFill(rp,18,y+f->tf_YSize/2-2,22,y+f->tf_YSize/2+2); s+=2; ind=32; }
    int x=ind; const char*url=NULL; int un=0; st=0;
    while(*s){
      if(!strncmp(s,"**",2)){st^=FSF_BOLD;s+=2;continue;} if(*s=='*'){st^=FSF_ITALIC;s++;continue;}
      if(*s=='['){const char*e=strstr(s,"](");url=e+2;un=strcspn(url,")");st|=FSF_UNDERLINED;s++;continue;}
      if(*s==']'){s+=2+un+1;url=NULL;st&=~FSF_UNDERLINED;continue;}
      int n=0; while(s[n]&&s[n]!=' '&&s[n]!='*'&&s[n]!='['&&s[n]!=']')n++; if(s[n]==' ')n++;
      IGraphics->SetSoftStyle(rp,st,FSF_BOLD|FSF_ITALIC|FSF_UNDERLINED);
      int tw=IGraphics->TextLength(rp,s,n);
      if(x>ind&&x+tw>W-12){x=ind;y+=f->tf_YSize+3;}
      run(rp,s,n,x,y+f->tf_Baseline,st,url?0xFF1A4FC0:base);
      if(url&&nlinks<8){links[nlinks].x=x;links[nlinks].y=y;links[nlinks].w=tw;links[nlinks].h=f->tf_YSize;links[nlinks].u=url;links[nlinks++].n=un;}
      x+=tw; s+=n; }
    y+=f->tf_YSize+(f==fb?8:10); }
  return y+off+8; }
static uint32 render(struct Hook*h,Object*o,struct gpRender*m){ (void)h; struct IBox b;
  if(m->MethodID!=GM_RENDER||!IIntuition->GetAttr(SPACE_RenderBox,o,(uint32*)&b)||b.Width<40||b.Height<20)return 0;
  struct BitMap*bm=IGraphics->AllocBitMap(b.Width,b.Height,32,BMF_DISPLAYABLE,m->gpr_RPort->BitMap); if(!bm)return 0;
  struct RastPort rp; IGraphics->InitRastPort(&rp); rp.BitMap=bm;   /* off-screen: no flicker, and it clips */
  struct Rectangle r={0,0,b.Width-1,b.Height-1}; (void)r;
  IGraphics->SetRPAttrs(&rp,RPTAG_APenColor,0xFFFAF8F2,TAG_DONE); IGraphics->RectFill(&rp,0,0,b.Width-1,b.Height-1);
  /* a layer gives the bitmap clipping */
  struct Layer_Info*li=ILayers->NewLayerInfo(); struct Layer*l=li?ILayers->CreateUpfrontLayer(li,bm,0,0,b.Width-1,b.Height-1,LAYERSIMPLE,NULL):NULL;
  if(l){ IGraphics->SetRPAttrs(l->rp,RPTAG_APenColor,0xFFFAF8F2,TAG_DONE); IGraphics->RectFill(l->rp,0,0,b.Width-1,b.Height-1);
    total=layout(l->rp,b.Width,top); vis=b.Height;
    IGraphics->BltBitMapRastPort(bm,0,0,m->gpr_RPort,b.Left,b.Top,b.Width,b.Height,0xC0); ILayers->DeleteLayer(0,l); }
  if(li)ILayers->DisposeLayerInfo(li); IGraphics->FreeBitMap(bm); return 0; }
static void redraw(void){ IIntuition->RefreshGList((struct Gadget*)space,w,NULL,1); }
static void sync(void){ int max=total-vis; if(max<0)max=0; int old=top; if(top>max)top=max; if(top<0)top=0;
  IIntuition->SetGadgetAttrs((struct Gadget*)scr,w,NULL,SCROLLER_Total,total,SCROLLER_Visible,vis,SCROLLER_Top,top,TAG_DONE); if(old!=top)redraw(); }
static uint32 idcmp(struct Hook*h,Object*o,struct IntuiMessage*m){ (void)h;(void)o; if(!w)return 0;
  if(m->Class==IDCMP_IDCMPUPDATE){ uint32 t=0; IIntuition->GetAttr(SCROLLER_Top,scr,&t); if((int)t!=top){top=t;redraw();} }
  else if(m->Class==IDCMP_EXTENDEDMOUSE&&m->Code==IMSGCODE_INTUIWHEELDATA){ top+=((struct IntuiWheelData*)m->IAddress)->WheelY*40; int max=total-vis; if(top>max)top=max; if(top<0)top=0; sync(); redraw(); }
  return 0; }
static struct TextFont*font(int size){ struct TextAttr a={"DejaVu Sans.font",size,0,0}; struct TextFont*f=IDiskfont->OpenDiskFont(&a);
  if(!f){a.ta_Name="topaz.font";a.ta_YSize=8;f=IGraphics->OpenFont(&a);} return f; }
int main(void){ int rc=20;
  static struct Hook rh={.h_Entry=(HOOKFUNC)render},ih={.h_Entry=(HOOKFUNC)idcmp};
  fb=font(15);fs=font(18);fh=font(26); struct MsgPort*port=IExec->AllocSysObject(ASOT_PORT,NULL);
  IExec->DebugPrintF("alpaca-page: fonts %s/%ld %s/%ld\n",fb->tf_Message.mn_Node.ln_Name,(long)fb->tf_YSize,fh->tf_Message.mn_Node.ln_Name,(long)fh->tf_YSize);
  win=IIntuition->NewObject(IWindow->WINDOW_GetClass(),NULL,WA_Title,"Alpaca page test",WA_CloseGadget,TRUE,WA_DragBar,TRUE,WA_DepthGadget,TRUE,WA_SizeGadget,TRUE,WA_Activate,TRUE,
    WA_Width,620,WA_Height,460,WA_IDCMP,IDCMP_CLOSEWINDOW|IDCMP_GADGETUP|IDCMP_MOUSEBUTTONS|IDCMP_IDCMPUPDATE|IDCMP_EXTENDEDMOUSE|IDCMP_NEWSIZE,WINDOW_Position,WPOS_CENTERSCREEN,WINDOW_AppPort,port,
    WINDOW_IDCMPHook,&ih,WINDOW_IDCMPHookBits,IDCMP_IDCMPUPDATE|IDCMP_EXTENDEDMOUSE,
    WINDOW_Layout,IIntuition->NewObject(ILayout->LAYOUT_GetClass(),NULL,LAYOUT_Orientation,LAYOUT_ORIENT_VERT,LAYOUT_SpaceOuter,TRUE,
      LAYOUT_AddChild,IIntuition->NewObject(ILayout->LAYOUT_GetClass(),NULL,LAYOUT_Orientation,LAYOUT_ORIENT_HORIZ,LAYOUT_SpaceInner,FALSE,
        LAYOUT_AddChild,space=IIntuition->NewObject(ISpace->SPACE_GetClass(),NULL,GA_ReadOnly,TRUE,SPACE_Transparent,TRUE,SPACE_MinWidth,300,SPACE_MinHeight,200,SPACE_RenderHook,&rh,SPACE_BevelStyle,BVS_FIELD,TAG_DONE),
        LAYOUT_AddChild,scr=IIntuition->NewObject(IScroller->SCROLLER_GetClass(),NULL,GA_ID,2,GA_RelVerify,TRUE,SCROLLER_Orientation,SORIENT_VERT,SCROLLER_ArrowDelta,30,SCROLLER_Total,100,SCROLLER_Visible,100,ICA_TARGET,ICTARGET_IDCMP,TAG_DONE),
        CHILD_WeightedWidth,0,TAG_DONE),
      LAYOUT_AddChild,IIntuition->NewObject(IButton->BUTTON_GetClass(),NULL,GA_ID,1,GA_RelVerify,TRUE,GA_Text,"_Next",TAG_DONE),CHILD_WeightedHeight,0,TAG_DONE),TAG_DONE);
  if(win&&(w=(struct Window*)IIntuition->IDoMethod(win,WM_OPEN,NULL))){ uint32 sig=0,res; uint16 code; int run_=1; rc=0; IIntuition->GetAttr(WINDOW_SigMask,win,&sig);
    redraw(); sync(); IExec->DebugPrintF("alpaca-page: open, height %ld of %ld, links %ld\n",(long)vis,(long)total,(long)nlinks);
    while(run_){ uint32 g=IExec->Wait(sig|SIGBREAKF_CTRL_C); if(g&SIGBREAKF_CTRL_C)break;
      while((res=IIntuition->IDoMethod(win,WM_HANDLEINPUT,&code))!=WMHI_LASTMSG) switch(res&WMHI_CLASSMASK){
        case WMHI_CLOSEWINDOW: run_=0; break;
        case WMHI_GADGETUP: IExec->DebugPrintF("alpaca-page: gadget %ld\n",(long)(res&WMHI_GADGETMASK)); if((res&WMHI_GADGETMASK)==1)run_=0; break;
        case WMHI_NEWSIZE: redraw(); sync(); break;
        case WMHI_MOUSEBUTTONS: if(code==SELECTDOWN){ struct IBox b; IIntuition->GetAttr(SPACE_RenderBox,space,(uint32*)&b); int mx=w->MouseX-b.Left,my=w->MouseY-b.Top;
          for(int i=0;i<nlinks;i++)if(mx>=links[i].x&&mx<links[i].x+links[i].w&&my>=links[i].y&&my<links[i].y+links[i].h){char u[100];snprintf(u,sizeof u,"%.*s",links[i].n,links[i].u);IExec->DebugPrintF("alpaca-page: link %s\n",u);break;} } break; } }
  }
  if(win)IIntuition->DisposeObject(win); IExec->FreeSysObject(ASOT_PORT,port); IGraphics->CloseFont(fb);IGraphics->CloseFont(fs);IGraphics->CloseFont(fh);
  IExec->DebugPrintF("alpaca-page: end %ld\n",(long)rc); return rc; }
