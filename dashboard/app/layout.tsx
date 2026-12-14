import "./style.css";
export const metadata = {
  title: "Jarvis · Control room",
  description: "Private device dashboard",
};
export default function Layout({ children }: { children: React.ReactNode }) {
  return (
    <html lang="en">
      <body>
        <main>
          <header>◈　JARVIS　 /　 CONTROL ROOM</header>
          {children}
        </main>
      </body>
    </html>
  );
}
