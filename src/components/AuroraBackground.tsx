import "../styles/global.css";
import ParticleBackground from "./ParticleBackground";

export default function AuroraBackground() {
  return (
    <>
      <div className="aurora-bg">
        <div className="aurora-orb orb-a" />
        <div className="aurora-orb orb-b" />
        <div className="aurora-orb orb-c" />
        <div className="aurora-orb orb-d" />
      </div>
      <ParticleBackground />
    </>
  );
}
